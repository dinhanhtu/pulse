//! Terminal capability detection (CT-005, INT-001): kitty query plus DA1 in one round trip,
//! 500 ms timeout, tmux aware.

use std::io::{self, Write};
use std::os::fd::AsFd;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;

use super::{Env, NoGraphics, Protocol, Reason, TerminalCaps, tmux};

pub const TIMEOUT: Duration = Duration::from_millis(500);

/// Where the terminal's replies come from. `Ok(0)` means nothing arrived within `wait`.
pub trait Source {
    fn read(&mut self, wait: Duration, buf: &mut [u8]) -> io::Result<usize>;
}

/// A tty (or pty) read with `poll`, so the 500 ms limit holds without a reader thread that
/// would later steal key presses from the event loop.
pub struct FdSource<F: AsFd>(pub F);

impl<F: AsFd> Source for FdSource<F> {
    fn read(&mut self, wait: Duration, buf: &mut [u8]) -> io::Result<usize> {
        let t = Timespec {
            tv_sec: wait.as_secs().try_into().unwrap_or(i64::MAX),
            tv_nsec: i64::from(wait.subsec_nanos()),
        };
        loop {
            let mut fds = [PollFd::new(&self.0, PollFlags::IN)];
            match poll(&mut fds, Some(&t)) {
                Ok(0) => return Ok(0),
                Ok(_) => break,
                Err(Errno::INTR) => {}
                Err(e) => return Err(e.into()),
            }
        }
        match rustix::io::read(&self.0, buf) {
            Ok(n) => Ok(n),
            Err(Errno::INTR | Errno::AGAIN) => Ok(0),
            Err(e) => Err(e.into()),
        }
    }
}

pub struct TermIo {
    out: Box<dyn Write>,
    input: Box<dyn Source>,
}

impl TermIo {
    pub fn new(out: impl Write + 'static, input: impl Source + 'static) -> Self {
        Self {
            out: Box::new(out),
            input: Box::new(input),
        }
    }

    pub fn stdio() -> Self {
        Self::new(io::stdout(), FdSource(rustix::stdio::stdin()))
    }
}

/// What the terminal said, however the bytes were split across reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Reply {
    pub kitty: bool,
    pub da1: bool,
    pub sixel: bool,
    pub cell_px: Option<(u16, u16)>,
}

pub fn parse_reply(buf: &[u8]) -> Reply {
    let mut r = Reply {
        kitty: find(buf, b"\x1b_Gi=31;OK\x1b\\").is_some(),
        ..Reply::default()
    };
    if let Some(csi) = find(buf, b"\x1b[6;") {
        let body = &buf[csi + 4..];
        if let Some(end) = body.iter().position(|&b| b == b't') {
            let mut n = body[..end].split(|&b| b == b';').map(num);
            if let (Some(Some(h)), Some(Some(w))) = (n.next(), n.next()) {
                r.cell_px = (w > 0 && h > 0).then_some((w, h));
            }
        }
    }
    if let Some(csi) = find(buf, b"\x1b[?") {
        let body = &buf[csi + 3..];
        if let Some(end) = body.iter().position(|b| (0x40..=0x7e).contains(b))
            && body[end] == b'c'
        {
            r.da1 = true;
            r.sixel = body[..end].split(|&b| b == b';').any(|a| a == b"4");
        }
    }
    r
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn num(s: &[u8]) -> Option<u16> {
    std::str::from_utf8(s).ok()?.parse().ok()
}

const KITTY_QUERY: &[u8] = b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\";
const DEFAULT_CELL: (u16, u16) = (8, 16);

pub fn detect(
    io: &mut TermIo,
    forced: Option<Protocol>,
    env: &Env,
) -> Result<TerminalCaps, NoGraphics> {
    let refuse = |reason| Err(NoGraphics { reason });
    if !env.is_tty {
        return refuse(Reason::NotATty);
    }
    if env.in_tmux && !env.tmux_passthrough {
        return refuse(Reason::TmuxNoPassthrough);
    }
    let pass = env.in_tmux;
    let mut q = Vec::new();
    if forced.is_none() {
        tmux::push(&mut q, pass, KITTY_QUERY);
    }
    if env.cell_px.is_none() {
        q.extend_from_slice(b"\x1b[16t");
    }
    if forced.is_none() {
        q.extend_from_slice(b"\x1b[c");
    }
    let reply = if q.is_empty() {
        Reply::default()
    } else {
        io.out.write_all(&q).and_then(|()| io.out.flush()).ok();
        wait_for(io, forced, pass)
    };
    let graphics = match forced {
        Some(p) => p,
        None if reply.kitty => Protocol::Kitty,
        None if reply.sixel => Protocol::Sixel,
        None => return refuse(Reason::Timeout),
    };
    Ok(TerminalCaps {
        graphics,
        cell_px: env.cell_px.or(reply.cell_px).unwrap_or(DEFAULT_CELL),
        in_tmux: pass,
        passthrough: pass,
    })
}

/// DA1 is answered last by every terminal that answers it, so outside tmux it ends the wait.
/// tmux answers DA1 itself and at once, so inside tmux only the kitty reply (or time) does.
fn wait_for(io: &mut TermIo, forced: Option<Protocol>, in_tmux: bool) -> Reply {
    let start = Instant::now();
    let (mut seen, mut buf) = (Vec::new(), [0u8; 256]);
    loop {
        let r = parse_reply(&seen);
        let done = match forced {
            Some(_) => r.cell_px.is_some(),
            None if in_tmux => r.kitty,
            None => r.da1,
        };
        let Some(left) = TIMEOUT
            .checked_sub(start.elapsed())
            .filter(|d| !d.is_zero())
        else {
            return r;
        };
        if done {
            return r;
        }
        match io.input.read(left, &mut buf) {
            Ok(n) if n > 0 => seen.extend_from_slice(&buf[..n]),
            _ => return r,
        }
    }
}
