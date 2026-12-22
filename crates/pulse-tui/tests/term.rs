//! FE-018 / TC-032: the terminal is restored after a normal exit, a panic and each signal.

mod common;

use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use common::Pty;

const LEAVE: &[u8] = b"\x1b[?1049l";
const SHOWN: &[u8] = b"\x1b[?25h";
const ENTERED: &[u8] = b"\x1b[?1049h";

fn probe() -> PathBuf {
    let exe = std::env::current_exe().expect("test exe");
    exe.parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("examples/term_probe")
}

fn spawn(pty: &Pty, how: &str) -> Child {
    let _ = pty.slave.as_raw_fd();
    Command::new(probe())
        .arg(how)
        .stdin(Stdio::from(pty.slave_file()))
        .stdout(Stdio::from(pty.slave_file()))
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn term_probe (run `cargo build --examples -p pulse-tui`)")
}

fn assert_restored(pty: &Pty, out: &mut Vec<u8>) {
    pty.read_until(out, LEAVE, Duration::from_secs(5));
    let text = String::from_utf8_lossy(out).into_owned();
    assert!(
        out.windows(LEAVE.len()).any(|w| w == LEAVE),
        "main screen restored: {text:?}"
    );
    assert!(
        out.windows(SHOWN.len()).any(|w| w == SHOWN),
        "cursor shown: {text:?}"
    );
    assert!(pty.is_cooked(), "line mode and echo are back");
}

#[test]
fn a_normal_exit_restores_the_terminal() {
    let pty = Pty::open().unwrap();
    let mut child = spawn(&pty, "exit");
    assert!(child.wait().unwrap().success());
    assert_restored(&pty, &mut Vec::new());
}

#[test]
fn a_panic_restores_the_terminal_before_the_process_dies() {
    let pty = Pty::open().unwrap();
    let mut child = spawn(&pty, "panic");
    assert!(!child.wait().unwrap().success());
    assert_restored(&pty, &mut Vec::new());
}

fn killed_by(sig: &str, code: i32) {
    let pty = Pty::open().unwrap();
    let mut child = spawn(&pty, "wait");
    let mut out = Vec::new();
    assert!(
        pty.read_until(&mut out, ENTERED, Duration::from_secs(5)),
        "probe took the screen"
    );
    assert!(!pty.is_cooked(), "raw while running");
    Command::new("kill")
        .args([sig, &child.id().to_string()])
        .status()
        .unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(code), "{sig}");
    assert_restored(&pty, &mut out);
}

#[test]
fn sigterm_restores_the_terminal() {
    killed_by("-TERM", 143);
}

#[test]
fn sighup_restores_the_terminal() {
    killed_by("-HUP", 129);
}

#[test]
fn sigint_restores_the_terminal() {
    killed_by("-INT", 130);
}
