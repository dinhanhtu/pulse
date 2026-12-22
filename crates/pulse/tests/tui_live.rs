//! FE-020: the real `pulse tui` on a pty that answers nothing but still draws and keeps running.
//! A terminal that never replies must not be asked anything beyond the CT-005 detection.
#![cfg(feature = "tui")]

#[path = "../../pulse-tui/tests/common/mod.rs"]
mod common;

use std::process::{Command, Stdio};
use std::time::Duration;

use common::Pty;
use rustix::termios::{Winsize, tcsetwinsize};

const CURSOR_QUERY: &[u8] = b"\x1b[6n";

#[test]
fn a_silent_terminal_is_never_asked_for_the_cursor_and_the_screen_still_draws() {
    let pty = Pty::open().unwrap();
    // A pty starts at 0x0, which leaves no room for a card.
    let size = Winsize {
        ws_row: 30,
        ws_col: 100,
        ws_xpixel: 800,
        ws_ypixel: 600,
    };
    tcsetwinsize(&pty.slave, size).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(["--no-state", "tui", "--graphics", "kitty"])
        .stdin(Stdio::from(pty.slave_file()))
        .stdout(Stdio::from(pty.slave_file()))
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn pulse");
    let mut out = Vec::new();
    let drawn = pty.read_until(&mut out, b"Memory", Duration::from_secs(8));
    let alive = child.try_wait().unwrap().is_none();
    pty.write(b"q");
    let status = child.wait().unwrap();
    let text = String::from_utf8_lossy(&out).into_owned();
    assert!(
        !out.windows(CURSOR_QUERY.len()).any(|w| w == CURSOR_QUERY),
        "no cursor position query: {text:?}"
    );
    assert!(drawn && alive, "cards drawn and still running: {text:?}");
    assert!(status.success(), "q leaves with 0: {status:?}");
}
