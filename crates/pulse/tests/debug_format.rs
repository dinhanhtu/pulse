//! BE-022 / TC-016: what `--debug` writes to stderr. Runs the real `pulse tui` on a pty; the
//! window half of the format (`backend`, `frames`) is checked in a headless compositor by
//! `scripts/debug-window.sh`, because a window needs one.
#![cfg(feature = "tui")]

#[path = "../../pulse-tui/tests/common/mod.rs"]
mod common;

// The rig serves several test files; this one uses only part of it.
#[allow(dead_code)]
mod pty_rig;

use std::io::Read;

use common::Pty;
use pty_rig::*;
use pulse_core::debug::parse;

type Event = (String, Vec<(String, String)>);

/// Every stderr line of a finished run, each parsed; a line that is not a debug line fails.
fn events(child: &mut std::process::Child) -> Vec<Event> {
    let mut text = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text.lines()
        .map(|l| parse(l).unwrap_or_else(|| panic!("not a debug line: {l:?} in {text:?}")))
        .collect()
}

fn get<'a>(e: &'a [Event], event: &str, key: &str) -> Option<&'a str> {
    let (_, f) = e.iter().find(|(n, _)| n == event)?;
    f.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

#[test]
fn a_forced_run_reports_the_detection_and_the_placement_count_and_nothing_else() {
    let pty = Pty::open().unwrap();
    size(&pty, 100, 30, 8, 20);
    let mut child = spawn(
        &pty,
        &["--debug", "--no-state", "tui", "--graphics", "kitty"],
        &[],
    );
    let mut out = Vec::new();
    assert!(pty.read_until(&mut out, b"a=T,", WAIT), "a chart was drawn");
    pty.write(b"q");
    assert_eq!(exit_code(&pty, &mut child, &mut out), Some(0));
    let e = events(&mut child);
    assert_eq!(get(&e, "detect", "protocol"), Some("kitty"));
    assert_eq!(get(&e, "detect", "source"), Some("forced"));
    assert_eq!(get(&e, "detect", "result"), Some("ok"));
    assert_eq!(get(&e, "detect", "cell_px"), Some("8x20"));
    assert_eq!(get(&e, "detect", "tmux"), Some("false"));
    let placed: u64 = get(&e, "frames", "placed").unwrap().parse().unwrap();
    assert!(placed > 0, "{e:?}");
    assert!(get(&e, "frames", "secs").is_some(), "{e:?}");
}

#[test]
fn a_terminal_that_answers_nothing_is_reported_as_refused_before_the_exit_3_message() {
    let pty = Pty::open().unwrap();
    size(&pty, 100, 30, 8, 20);
    let mut child = spawn(&pty, &["--debug", "--no-state", "tui"], &[]);
    let mut out = Vec::new();
    assert_eq!(exit_code(&pty, &mut child, &mut out), Some(3));
    let mut text = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    let first = text.lines().next().unwrap();
    let (event, f) = parse(first).unwrap_or_else(|| panic!("first line is a debug line: {text:?}"));
    assert_eq!(event, "detect");
    assert!(f.contains(&("result".into(), "refused".into())), "{f:?}");
    assert!(f.contains(&("reason".into(), "timeout".into())), "{f:?}");
    assert!(
        text.contains("no image protocol answered"),
        "message kept: {text:?}"
    );
}

#[test]
fn without_debug_stderr_stays_empty_on_a_normal_run() {
    let pty = Pty::open().unwrap();
    let (mut child, mut out) = running(&pty);
    pty.write(b"q");
    assert_eq!(exit_code(&pty, &mut child, &mut out), Some(0));
    let mut text = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert!(text.is_empty(), "{text:?}");
}
