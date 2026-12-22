use std::io::ErrorKind;
use std::time::Duration;

use super::*;
use crate::config::{HardCap, parse};
use crate::fake::{Fake, FakeSpawner};
use crate::runner::run_timed;
use crate::spawn::ExitKind;
use crate::watchdog::Timing;

const FAST: Timing = Timing {
    deadline: Duration::from_millis(100),
    poll: Duration::from_millis(2),
    rss_every: Duration::from_millis(4),
};

fn cfg(cap: &str) -> ExplainConfig {
    parse(&format!(
        "[runtime]\nkind = \"custom\"\ncommand = \"/bin/rt\"\nargs = [\"{{prompt}}\"]\nhard_cap = \"{cap}\"\n[limits]\nmemory_mib = 512\n"
    ))
    .unwrap()
}

fn spec() -> RuntimeSpec {
    RuntimeSpec {
        program: "/bin/rt".into(),
        argv: vec!["a b".into(), "--x".into()],
    }
}

#[test]
fn the_wrapped_program_is_a_user_scope_with_memory_and_no_swap() {
    let w = wrap(spec(), 512);
    assert_eq!(w.program, std::path::PathBuf::from("systemd-run"));
    assert_eq!(
        w.argv,
        [
            "--user",
            "--scope",
            "--quiet",
            "-p",
            "MemoryMax=512M",
            "-p",
            "MemorySwapMax=0",
            "--",
            "/bin/rt",
            "a b",
            "--x"
        ]
    );
}

#[test]
fn off_changes_nothing_and_starts_nothing() {
    let mut c = cfg("off");
    let mut s = FakeSpawner::failing(ErrorKind::NotFound);
    assert_eq!(resolve(&mut c, &mut s), None);
    assert_eq!(c.hard_cap, HardCap::Off);
    assert!(s.specs.is_empty());
}

#[test]
fn auto_stays_on_when_a_trial_scope_starts() {
    let mut c = cfg("auto");
    let mut s = FakeSpawner::with(Fake::new(1, ExitKind::Code(0), None));
    assert_eq!(resolve_within(&mut c, &mut s, &FAST), None);
    assert_eq!(c.hard_cap, HardCap::Auto);
    assert_eq!(s.specs.len(), 1);
    assert_eq!(s.specs[0].program, std::path::PathBuf::from("systemd-run"));
    assert_eq!(s.specs[0].argv.last().map(String::as_str), Some("true"));
    assert!(s.specs[0].argv.contains(&"MemoryMax=512M".to_owned()));
}

#[test]
fn auto_falls_back_to_the_soft_cap_with_one_line_when_unusable() {
    for mut s in [
        FakeSpawner::failing(ErrorKind::NotFound),
        FakeSpawner::with(Fake::new(0, ExitKind::Code(1), None)),
        FakeSpawner::with(Fake::new(u32::MAX, ExitKind::Code(0), None)),
    ] {
        let mut c = cfg("auto");
        let note = resolve_within(&mut c, &mut s, &FAST).expect("a note");
        assert_eq!(c.hard_cap, HardCap::Off);
        assert!(
            !note.contains('\n') && note.contains("hard_cap") && note.contains("soft"),
            "{note}"
        );
    }
}

#[test]
fn the_runtime_is_wrapped_only_when_the_hard_cap_is_on() {
    for (cap, program) in [("off", "/bin/rt"), ("auto", "systemd-run")] {
        let mut s = FakeSpawner::with(Fake::new(0, ExitKind::Code(0), None).printing(b"ok", b""));
        let out = run_timed(&cfg(cap), "p", 4, &mut s, &FAST);
        assert!(
            matches!(out, crate::outcome::ExplainOutcome::Text(_)),
            "{out:?}"
        );
        assert_eq!(
            s.specs[0].program,
            std::path::PathBuf::from(program),
            "{cap}"
        );
    }
}
