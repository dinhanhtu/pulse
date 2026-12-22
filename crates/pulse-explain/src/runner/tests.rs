use std::io::ErrorKind;
use std::time::Duration;

use super::*;
use crate::config::parse;
use crate::fake::{Fake, FakeSpawner};
use crate::outcome::{ExplainOutcome as O, Reason as R};
use crate::spawn::ExitKind;

const FAST: Timing = Timing {
    deadline: Duration::from_millis(120),
    poll: Duration::from_millis(2),
    rss_every: Duration::from_millis(4),
};

fn cfg(extra_limits: &str, model: &str) -> ExplainConfig {
    parse(&format!(
        "[runtime]\nkind = \"llama-cli\"\nmodel = \"{model}\"\n[limits]\nmemory_mib = 256\n{extra_limits}"
    ))
    .unwrap()
}

/// A real file of the given size (sparse, so it costs nothing).
struct Model(std::path::PathBuf);

impl Model {
    fn of_mib(name: &str, mib: u64) -> Self {
        let p =
            std::env::temp_dir().join(format!("pulse-explain-{}-{name}.gguf", std::process::id()));
        std::fs::File::create(&p)
            .unwrap()
            .set_len(mib << 20)
            .unwrap();
        Self(p)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn go(c: &ExplainConfig, s: &mut FakeSpawner) -> O {
    run_timed(c, "prompt", 4, s, &FAST)
}

fn reason(o: O) -> R {
    match o {
        O::Failure(f) => f.reason,
        O::Text(t) => panic!("expected a failure, got text {t:?}"),
    }
}

#[test]
fn a_good_run_returns_the_sanitised_text() {
    let m = Model::of_mib("good", 10);
    let child =
        Fake::new(2, ExitKind::Code(0), Some(50)).printing(b"  It is the disk.\x1b[31m\n", b"");
    let mut s = FakeSpawner::with(child);
    assert_eq!(
        go(&cfg("", m.path()), &mut s),
        O::Text("It is the disk.[31m".into())
    );
    assert_eq!(s.specs.len(), 1);
}

#[test]
fn no_model_configured_or_missing_never_starts_the_runtime() {
    let mut s = FakeSpawner::with(Fake::new(0, ExitKind::Code(0), None));
    let none = parse("[runtime]\nkind = \"llama-cli\"\n").unwrap();
    assert_eq!(reason(go(&none, &mut s)), R::NoModel);
    assert_eq!(
        reason(go(&cfg("", "/nonexistent/m.gguf"), &mut s)),
        R::NoModel
    );
    assert!(s.specs.is_empty());
}

#[test]
fn a_model_over_eighty_percent_of_the_cap_is_refused_before_the_start() {
    let big = Model::of_mib("big", 206); // cap 256 MiB, limit 204.8
    let edge = Model::of_mib("edge", 204);
    let mut s = FakeSpawner::with(Fake::new(0, ExitKind::Code(0), None).printing(b"ok", b""));
    let o = go(&cfg("", big.path()), &mut s);
    assert_eq!(reason(o.clone()), R::NoModel);
    assert!(
        matches!(&o, O::Failure(f) if f.message.contains("memory_mib")),
        "{o:?}"
    );
    assert!(s.specs.is_empty());
    assert!(matches!(go(&cfg("", edge.path()), &mut s), O::Text(_)));
}

#[test]
fn ollama_needs_a_name_but_no_file() {
    let c = parse("[runtime]\nkind = \"ollama\"\nmodel = \"tiny:3b\"\n").unwrap();
    let mut s = FakeSpawner::with(Fake::new(0, ExitKind::Code(0), None).printing(b"ok", b""));
    assert!(matches!(go(&c, &mut s), O::Text(_)));
    let nameless = parse("[runtime]\nkind = \"ollama\"\n").unwrap();
    assert_eq!(reason(go(&nameless, &mut s)), R::NoModel);
}

#[test]
fn a_program_that_cannot_start_is_no_runtime_and_says_what_to_do() {
    let m = Model::of_mib("norun", 1);
    for kind in [ErrorKind::NotFound, ErrorKind::PermissionDenied] {
        let o = go(&cfg("", m.path()), &mut FakeSpawner::failing(kind));
        assert!(
            matches!(&o, O::Failure(f) if f.reason == R::NoRuntime
            && f.message.contains("llama-cli") && f.message.contains("--print-config-example")),
            "{o:?}"
        );
    }
}

#[test]
fn a_non_zero_exit_carries_the_status_and_the_end_of_stderr() {
    let m = Model::of_mib("fail", 1);
    let child = Fake::new(1, ExitKind::Code(3), None)
        .printing(b"partial", b"loading\nerror: bad vocab\x07\n");
    let o = go(&cfg("", m.path()), &mut FakeSpawner::with(child));
    match o {
        O::Failure(f) => {
            assert_eq!(f.reason, R::RuntimeFailed);
            assert!(
                f.message.contains("status 3") && f.message.contains("bad vocab"),
                "{}",
                f.message
            );
            assert!(!f.message.contains('\x07'));
        }
        O::Text(t) => panic!("{t}"),
    }
}

#[test]
fn a_signal_is_a_failure_not_a_text() {
    let m = Model::of_mib("sig", 1);
    let child = Fake::new(0, ExitKind::Signal(11), None).printing(b"text", b"");
    let o = go(&cfg("", m.path()), &mut FakeSpawner::with(child));
    assert!(
        matches!(&o, O::Failure(f) if f.reason == R::RuntimeFailed && f.message.contains("signal 11")),
        "{o:?}"
    );
}

#[test]
fn timeout_and_memory_breach_kill_the_child_and_name_the_limit() {
    let m = Model::of_mib("kill", 1);
    let slow = Fake::new(u32::MAX, ExitKind::Code(0), Some(10));
    let killed = slow.killed.clone();
    let o = go(
        &cfg("timeout_secs = 5\n", m.path()),
        &mut FakeSpawner::with(slow),
    );
    assert!(
        matches!(&o, O::Failure(f) if f.reason == R::Timeout && f.message.contains("timeout_secs")),
        "{o:?}"
    );
    assert!(killed.load(std::sync::atomic::Ordering::SeqCst));

    let hog = Fake::new(u32::MAX, ExitKind::Code(0), Some(300));
    let o = go(&cfg("", m.path()), &mut FakeSpawner::with(hog));
    assert!(
        matches!(&o, O::Failure(f) if f.reason == R::RuntimeFailed
        && f.message.contains("memory_mib") && f.message.contains("300")),
        "{o:?}"
    );
}

#[test]
fn nothing_printed_is_exit_9_even_when_only_whitespace_or_controls() {
    let m = Model::of_mib("empty", 1);
    for out in [&b""[..], b" \n\t ", b"\x1b\x07\x00"] {
        let child = Fake::new(0, ExitKind::Code(0), None).printing(out, b"");
        assert_eq!(
            reason(go(&cfg("", m.path()), &mut FakeSpawner::with(child))),
            R::EmptyOutput
        );
    }
}
