//! Protocol detection and escape-sequence emitters (INT-001, INT-002).
use std::io::{Read, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Kitty,
    Sixel,
    None,
}

/// Replies arrive on stdin; read them on a thread so the 500 ms limit is real.
pub fn spawn_reader() -> mpsc::Receiver<u8> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for b in std::io::stdin().lock().bytes().map_while(Result::ok) {
            if tx.send(b).is_err() {
                break;
            }
        }
    });
    rx
}

pub fn wrap_tmux(seq: &str) -> String {
    format!("\x1bPtmux;{}\x1b\\", seq.replace('\x1b', "\x1b\x1b"))
}

/// Kitty is asked first with a 1x1 query image; DA1 goes last because every terminal answers it,
/// so its reply means "no more answers are coming" and the wait can end early.
pub fn detect(rx: &mpsc::Receiver<u8>, in_tmux: bool) -> (Protocol, Duration, String) {
    let query = "\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\";
    let query = if in_tmux {
        wrap_tmux(query)
    } else {
        query.to_owned()
    };
    let mut out = std::io::stdout();
    let _ = write!(out, "{query}\x1b[c");
    let _ = out.flush();
    let start = Instant::now();
    let mut buf = Vec::new();
    while let Some(left) = TIMEOUT.checked_sub(start.elapsed()) {
        match rx.recv_timeout(left) {
            Ok(b) => buf.push(b),
            Err(_) => break,
        }
        let kitty_reply = buf.windows(8).any(|w| w == b"\x1b_Gi=31;") && buf.ends_with(b"\x1b\\");
        let da1_reply = buf.last() == Some(&b'c') && buf.windows(3).any(|w| w == b"\x1b[?");
        // A terminal answers in order, so DA1 means "no kitty reply is coming". tmux answers DA1 itself,
        // before the outer terminal replies through passthrough, so inside tmux only the kitty reply ends the wait.
        if kitty_reply || (da1_reply && !in_tmux) {
            break;
        }
    }
    let text = String::from_utf8_lossy(&buf).replace('\x1b', "^[");
    let kitty = text.contains("_Gi=31;OK");
    let da1 = text
        .split("^[[?")
        .nth(1)
        .and_then(|s| s.split('c').next())
        .unwrap_or("");
    let sixel = da1.split(';').any(|a| a == "4");
    let protocol = if kitty {
        Protocol::Kitty
    } else if sixel {
        Protocol::Sixel
    } else {
        Protocol::None
    };
    (protocol, start.elapsed(), text)
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = u32::from(c[0]) << 16
            | u32::from(*c.get(1).unwrap_or(&0)) << 8
            | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            s.push(if i <= c.len() {
                B64[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    s
}

/// One APC sequence per 4096-byte chunk, as the protocol requires.
pub fn kitty_chunks(rgba: &[u8], w: u32, h: u32) -> Vec<String> {
    let b64 = base64(rgba);
    let parts: Vec<&str> = b64
        .as_bytes()
        .chunks(4096)
        .map(|c| std::str::from_utf8(c).expect("ascii"))
        .collect();
    let last = parts.len() - 1;
    parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let more = u8::from(i != last);
            let head = if i == 0 {
                format!("a=T,f=32,s={w},v={h},q=2,m={more}")
            } else {
                format!("m={more}")
            };
            format!("\x1b_G{head};{p}\x1b\\")
        })
        .collect()
}
