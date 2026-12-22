//! Driving the real `pulse tui` from a pty: size, signals, and reading what it wrote.

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use super::common::Pty;
use rustix::termios::{Winsize, tcsetwinsize};

pub const LEAVE: &[u8] = b"\x1b[?1049l";
pub const SHOWN: &[u8] = b"\x1b[?25h";
pub const DELETE_ALL: &[u8] = b"\x1b_Ga=d,d=a\x1b\\";
pub const WAIT: Duration = Duration::from_secs(20);

pub fn size(pty: &Pty, cols: u16, rows: u16, cell_w: u16, cell_h: u16) {
    let w = Winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: cols * cell_w,
        ws_ypixel: rows * cell_h,
    };
    tcsetwinsize(&pty.slave, w).unwrap();
}

pub fn spawn(pty: &Pty, args: &[&str], env: &[(&str, &str)]) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_pulse"));
    c.args(args)
        .env_remove("TMUX")
        // crossterm drops every colour when NO_COLOR is set; these tests read the colours drawn.
        .env_remove("NO_COLOR")
        .stdin(Stdio::from(pty.slave_file()))
        .stdout(Stdio::from(pty.slave_file()))
        .stderr(Stdio::piped());
    for (k, v) in env {
        c.env(k, v);
    }
    c.spawn().expect("spawn pulse")
}

pub fn running(pty: &Pty) -> (Child, Vec<u8>) {
    size(pty, 100, 30, 8, 20);
    let mut child = spawn(pty, &["--no-state", "tui", "--graphics", "kitty"], &[]);
    let mut out = Vec::new();
    let up = pty.read_until(&mut out, b"Memory", WAIT) && pty.read_until(&mut out, b"a=T,", WAIT);
    assert!(
        up,
        "cards and a chart drawn: {:?}",
        String::from_utf8_lossy(&out)
    );
    assert!(child.try_wait().unwrap().is_none());
    (child, out)
}

pub fn signal(child: &Child, sig: &str) {
    Command::new("kill")
        .args([sig, &child.id().to_string()])
        .status()
        .unwrap();
}

/// Waits for the exit while reading the terminal: a program whose output nobody reads blocks in
/// `write` and never sees the key or the signal.
pub fn exit_code(pty: &Pty, child: &mut Child, out: &mut Vec<u8>) -> Option<i32> {
    let end = std::time::Instant::now() + WAIT;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code();
        }
        if std::time::Instant::now() > end {
            child.kill().unwrap();
            panic!("still running after {WAIT:?}");
        }
        out.extend(pty.read_some(Duration::from_millis(50)));
    }
}

pub fn find(out: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    let tail = out.get(from..)?;
    tail.windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + from)
}

/// (columns, pixel width) of every chart image sent after `from`.
pub fn placements(out: &[u8], from: usize) -> Vec<(u32, u32)> {
    let text = String::from_utf8_lossy(&out[from..]).into_owned();
    let field = |head: &str, k: &str| {
        head.split(',')
            .find_map(|f| f.strip_prefix(k)?.strip_prefix('=')?.parse().ok())
    };
    text.split("_Ga=T,")
        .skip(1)
        .filter_map(|p| {
            let head = p.split(';').next()?;
            Some((field(head, "c")?, field(head, "s")?))
        })
        .collect()
}

pub fn assert_restored(pty: &Pty, out: &mut Vec<u8>, what: &str) {
    pty.read_until(out, LEAVE, WAIT);
    let text = String::from_utf8_lossy(out).into_owned();
    let leave = find(out, LEAVE, 0).unwrap_or_else(|| panic!("{what}: main screen back: {text:?}"));
    let del = out.windows(DELETE_ALL.len()).rposition(|w| w == DELETE_ALL);
    assert!(
        del.is_some_and(|d| d < leave),
        "{what}: images deleted first"
    );
    assert!(find(out, SHOWN, 0).is_some(), "{what}: cursor shown");
    assert!(pty.is_cooked(), "{what}: line mode and echo are back");
}
