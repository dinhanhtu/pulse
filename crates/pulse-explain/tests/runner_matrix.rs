//! QA-010: the failure matrix of CT-007 against a real child process, no model needed.

mod matrix_rig;

use matrix_rig::{PidSpy, SCRIPT, custom, sparse_file};
use pulse_explain::config;
use pulse_explain::outcome::{ExplainOutcome as O, Reason as R};
use pulse_explain::runner::run;

fn go(cfg: &config::ExplainConfig) -> (O, PidSpy) {
    let mut spy = PidSpy::default();
    let out = run(cfg, "why is it slow", &mut spy);
    spy.assert_all_reaped();
    (out, spy)
}

fn failure(o: &O) -> (R, &str) {
    match o {
        O::Failure(f) => (f.reason, &f.message),
        O::Text(t) => panic!("expected a failure, got {t:?}"),
    }
}

#[test]
fn a_good_run_gives_the_text() {
    let (o, spy) = go(&custom("ok"));
    assert_eq!(
        o,
        O::Text("The disk is busy; a backup is reading it.".into())
    );
    assert_eq!(spy.pids.lock().unwrap().len(), 1);
}

#[test]
fn no_runtime_is_5_and_starts_nothing() {
    let mut c = custom("ok");
    c.command = "/nonexistent/runtime".into();
    let (o, spy) = go(&c);
    assert_eq!(failure(&o).0.exit_code(), 5);
    assert!(spy.pids.lock().unwrap().is_empty());
}

#[test]
fn no_model_and_a_model_over_the_cap_are_6_before_any_start() {
    let c = config::parse("[runtime]\nkind = \"llama-cli\"\nmodel = \"/nonexistent/m.gguf\"\n")
        .unwrap();
    let (o, spy) = go(&c);
    assert_eq!(failure(&o).0.exit_code(), 6);
    assert!(spy.pids.lock().unwrap().is_empty());

    let m = sparse_file("over");
    std::fs::File::options()
        .write(true)
        .open(&m)
        .unwrap()
        .set_len(300 << 20)
        .unwrap();
    let mut c = config::parse(&format!(
        "[runtime]\nkind = \"llama-cli\"\nmodel = \"{}\"\n",
        m.display()
    ))
    .unwrap();
    c.memory_mib = 256;
    let (o, spy) = go(&c);
    std::fs::remove_file(&m).unwrap();
    assert_eq!(failure(&o).0.exit_code(), 6);
    assert!(spy.pids.lock().unwrap().is_empty());
}

#[test]
fn a_non_zero_exit_and_a_signal_are_7_with_the_reason_on_stderr() {
    let (o, _) = go(&custom("fail"));
    let (r, msg) = failure(&o);
    assert_eq!(r.exit_code(), 7);
    assert!(
        msg.contains("status 3") && msg.contains("unsupported vocab"),
        "{msg}"
    );
    let (o, _) = go(&custom("signal"));
    let (r, msg) = failure(&o);
    assert_eq!(r.exit_code(), 7);
    assert!(msg.contains("signal 9"), "{msg}");
}

#[test]
fn a_memory_breach_stops_the_child_and_is_7() {
    let mut c = custom("hog");
    c.memory_mib = 8;
    let (o, _) = go(&c);
    let (r, msg) = failure(&o);
    assert_eq!(r.exit_code(), 7);
    assert!(msg.contains("limits.memory_mib = 8"), "{msg}");
}

#[test]
fn a_run_past_the_timeout_is_8_and_the_sleeping_child_is_gone() {
    let mut c = custom("sleep");
    c.timeout_secs = 1;
    let start = std::time::Instant::now();
    let (o, _) = go(&c);
    assert_eq!(failure(&o).0.exit_code(), 8);
    assert!(start.elapsed().as_secs() < 5, "stopped near the 1 s limit");
}

#[test]
fn empty_output_is_9() {
    assert_eq!(failure(&go(&custom("empty")).0).0.exit_code(), 9);
}

#[test]
fn hostile_output_is_cleaned_and_huge_output_is_capped() {
    let (o, _) = go(&custom("hostile"));
    let O::Text(t) = o else { panic!("{o:?}") };
    assert!(
        t.chars().all(|c| c == '\n' || c == '\t' || !c.is_control()),
        "{t:?}"
    );
    assert!(!t.contains('\u{202e}') && !t.contains('\x1b'), "{t:?}");
    assert!(t.contains("red") && t.contains("evil"));
    let (o, _) = go(&custom("huge"));
    let O::Text(t) = o else { panic!("{o:?}") };
    assert!(t.len() <= pulse_explain::sanitize::MAX_BYTES);
}

#[test]
fn the_llama_cli_preset_passes_the_prompt_as_one_argument_with_no_shell() {
    let model = sparse_file("echo-args");
    let marker = std::env::temp_dir().join(format!("pulse-pwn-{}", std::process::id()));
    let prompt = format!("x; touch {} $(id) `id`", marker.display());
    let c = config::parse(&format!(
        "[runtime]\nkind = \"llama-cli\"\ncommand = \"{SCRIPT}\"\nmodel = \"{}\"\nthreads = 2\n",
        model.display()
    ))
    .unwrap();
    let mut spy = PidSpy::default();
    let out = run(&c, &prompt, &mut spy);
    std::fs::remove_file(&model).unwrap();
    spy.assert_all_reaped();
    let O::Text(t) = out else { panic!("{out:?}") };
    assert!(t.starts_with("ARG:-m\n"), "{t}");
    for want in [
        "ARG:--no-conversation",
        "ARG:--offline",
        "ARG:--log-disable",
        "ARG:-t\nARG:2\n",
    ] {
        assert!(t.contains(want), "{want} missing in {t}");
    }
    assert!(t.contains(&format!("ARG:{prompt}\n")), "{t}");
    assert!(!marker.exists(), "the prompt was run by a shell");
}
