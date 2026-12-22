//! QA-015 / TC-029, TC-030, TC-032: the real `pulse tui` on a pty. The test is the terminal: it
//! sets the window size, resizes it, sends signals and reads every byte the program writes.
//! (A panic cannot be provoked in the shipped binary; it is proven on the same `Guard` by
//! `pulse-tui/tests/term.rs`.)
#![cfg(feature = "tui")]

#[path = "../../pulse-tui/tests/common/mod.rs"]
mod common;

mod pty_rig;

use std::fs;
use std::process::{Command, Stdio};
use std::time::Duration;

use common::Pty;
use pty_rig::*;

#[test]
fn stdout_redirected_to_a_file_exits_2_and_writes_nothing_to_it() {
    let pty = Pty::open().unwrap();
    let path = std::env::temp_dir().join(format!("pulse-pty-out-{}.txt", std::process::id()));
    let file = fs::File::create(&path).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(["--no-state", "tui"])
        .stdin(Stdio::from(pty.slave_file()))
        .stdout(file)
        .output()
        .unwrap();
    let written = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(
        written.is_empty(),
        "no escape sequence in the file: {written:?}"
    );
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(err.lines().count(), 1, "one line on stderr: {err:?}");
}

#[test]
fn q_sigint_and_sigterm_each_restore_the_terminal_and_delete_the_images() {
    for (how, code) in [("q", 0), ("-INT", 130), ("-TERM", 143)] {
        let pty = Pty::open().unwrap();
        let (mut child, mut out) = running(&pty);
        if how == "q" {
            pty.write(b"q");
        } else {
            signal(&child, how);
        }
        assert_eq!(exit_code(&pty, &mut child, &mut out), Some(code), "{how}");
        assert_restored(&pty, &mut out, how);
    }
}

#[test]
fn a_resize_deletes_the_old_images_and_draws_at_the_new_cell_size() {
    let pty = Pty::open().unwrap();
    let (mut child, out) = running(&pty);
    let before = placements(&out, 0);
    let mut out = Vec::new();
    // Wider and with bigger cells: the pixel size of a chart is the cell count times the cell width.
    size(&pty, 120, 40, 10, 22);
    signal(&child, "-WINCH");
    assert!(
        pty.read_until(&mut out, DELETE_ALL, WAIT),
        "stale images deleted"
    );
    // Whatever was in flight from before the resize ends at the delete.
    let cleared = find(&out, DELETE_ALL, 0).unwrap();
    out.drain(..cleared);
    assert!(
        pty.read_until(&mut out, b"_Ga=T,", WAIT),
        "charts sent again"
    );
    pty.read_until(&mut out, b"never-appears", Duration::from_millis(1500));
    let after = placements(&out, 0);
    assert!(!after.is_empty());
    assert!(
        after.iter().all(|&(c, s)| s == c * 10),
        "pixel width = columns x the new 10 px cell: {after:?}"
    );
    assert!(
        before.iter().all(|&(c, s)| s == c * 8),
        "before: 8 px cells: {before:?}"
    );
    pty.write(b"q");
    assert_eq!(exit_code(&pty, &mut child, &mut out), Some(0));
}

#[test]
fn too_small_is_one_message_with_no_images_and_enlarging_brings_everything_back() {
    let pty = Pty::open().unwrap();
    let (mut child, _) = running(&pty);
    let mut out = Vec::new();
    size(&pty, 30, 10, 8, 20);
    signal(&child, "-WINCH");
    assert!(pty.read_until(&mut out, b"Terminal too small", WAIT));
    assert!(find(&out, DELETE_ALL, 0).is_some(), "no residue images");
    let small = out.len();
    pty.read_until(&mut out, b"never-appears", Duration::from_millis(1500));
    assert!(
        placements(&out, small).is_empty(),
        "no image while too small"
    );
    let mut back = Vec::new();
    size(&pty, 100, 30, 8, 20);
    signal(&child, "-WINCH");
    assert!(pty.read_until(&mut back, b"Memory", WAIT));
    assert!(pty.read_until(&mut back, b"_Ga=T,", WAIT));
    assert!(!placements(&back, 0).is_empty());
    pty.write(b"q");
    assert_eq!(exit_code(&pty, &mut child, &mut back), Some(0));
}

#[test]
fn no_graphics_exits_3_and_leaves_the_terminal_as_found() {
    let pty = Pty::open().unwrap();
    size(&pty, 100, 30, 8, 20);
    let mut child = spawn(&pty, &["--no-state", "tui"], &[]);
    let mut err = String::new();
    std::io::Read::read_to_string(child.stderr.as_mut().unwrap(), &mut err).unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(3), "{err}");
    assert!(!err.trim().is_empty(), "the reason is on stderr");
    assert!(pty.is_cooked());
}

#[test]
fn inside_tmux_without_passthrough_exit_3_names_the_fix() {
    let pty = Pty::open().unwrap();
    size(&pty, 100, 30, 8, 20);
    // A socket that does not exist: asking tmux fails, which reads as passthrough off.
    let mut child = spawn(
        &pty,
        &["--no-state", "tui"],
        &[("TMUX", "/nonexistent/tmux,1,0")],
    );
    let mut err = String::new();
    std::io::Read::read_to_string(child.stderr.as_mut().unwrap(), &mut err).unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(3), "{err}");
    assert!(err.contains("set -g allow-passthrough on"), "{err}");
}
