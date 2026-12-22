//! CT-004 / TC-029: flags, exit codes and what reaches stdout. Runs the real binary with
//! piped stdio, so no window is created and no terminal is touched.

use std::process::{Command, Output};

fn pulse(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(args)
        .output()
        .expect("run pulse")
}

fn code(o: &Output) -> i32 {
    o.status.code().expect("exited normally")
}

#[test]
fn tui_without_a_terminal_exits_2_with_clean_stdout() {
    let o = pulse(&["tui"]);
    assert_eq!(code(&o), 2);
    assert!(
        o.stdout.is_empty(),
        "no escape sequences or text on stdout: {:?}",
        o.stdout
    );
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(err.lines().count(), 1, "one line on stderr: {err:?}");
    assert!(err.contains("not a tty"));
}

#[test]
fn every_documented_flag_is_accepted_by_tui() {
    // Parsing succeeds, so the first thing to refuse is the missing terminal (2), not usage (64).
    let o = pulse(&[
        "--theme",
        "light",
        "--interval",
        "0.5",
        "--read-only",
        "--no-state",
        "--reduce-motion",
        "--debug",
        "tui",
        "--graphics",
        "kitty",
    ]);
    assert_eq!(code(&o), 2, "{}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn usage_errors_exit_64_with_usage_on_stderr_and_nothing_on_stdout() {
    for args in [
        &["--interval", "0.2"][..],
        &["--interval", "9"],
        &["--theme", "red"],
        &["--nope"],
        &["--graphics", "sixel"],
    ] {
        let o = pulse(args);
        assert_eq!(code(&o), 64, "{args:?}");
        assert!(o.stdout.is_empty(), "{args:?}");
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("Usage:"),
            "{args:?}"
        );
    }
}

#[test]
fn version_and_help_go_to_stdout_and_exit_0() {
    let v = pulse(&["--version"]);
    assert_eq!(code(&v), 0);
    assert!(String::from_utf8_lossy(&v.stdout).starts_with("pulse 0.1.0"));
    let h = pulse(&["--help"]);
    assert_eq!(code(&h), 0);
    let text = String::from_utf8_lossy(&h.stdout);
    for flag in [
        "--theme",
        "--interval",
        "--read-only",
        "--no-state",
        "--reduce-motion",
        "--debug",
        "tui",
    ] {
        assert!(text.contains(flag), "help lacks {flag}");
    }
    assert!(String::from_utf8_lossy(&pulse(&["tui", "--help"]).stdout).contains("--graphics"));
    assert!(h.stderr.is_empty());
}
