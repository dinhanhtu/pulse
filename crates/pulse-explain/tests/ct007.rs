//! Contract PLS-WHY-CT-007: the scrubber, the prompt and the config (TC-032, TC-033, TC-038, TC-039).
//! The property test feeds hostile strings through every string field a `Diagnosis` has and holds
//! the prompt to equal the one of a benign twin and to use only template words.

use std::process::Command;

use pulse_explain::input::Machine;
use pulse_explain::{prompt, scrub};

mod support;
use support::{Lcg, diagnosis, hostile, vocabulary, words};

const MACHINE: Machine = Machine {
    cpus: 8,
    mem_gib: 16,
};
const CASES: u64 = 1200;

#[test]
fn hostile_strings_never_change_the_prompt_and_it_stays_template_only() {
    let vocab = vocabulary();
    for seed in 0..CASES {
        let mut hr = Lcg(seed ^ 0xdead_beef);
        let hostile_d = diagnosis(seed, &mut || hostile(&mut hr));
        let benign_d = diagnosis(seed, &mut || "x".to_owned());
        let got = prompt(&scrub(&hostile_d, &MACHINE));
        assert_eq!(got, prompt(&scrub(&benign_d, &MACHINE)), "case {seed}");
        assert!(got.len() <= 2048, "case {seed}: {} bytes", got.len());
        assert!(got.is_ascii(), "case {seed}");
        assert!(
            got.chars().all(|c| c == '\n' || !c.is_control()),
            "case {seed}"
        );
        let stray: Vec<_> = words(&got).difference(&vocab).cloned().collect();
        assert!(
            stray.is_empty(),
            "case {seed}: words outside the template: {stray:?}"
        );
    }
}

#[test]
fn the_vocabulary_check_would_catch_a_leaked_word() {
    let vocab = vocabulary();
    assert!(words("a stray unit name svc-a").difference(&vocab).count() > 0);
    assert!(vocab.contains("critical") && vocab.contains("NVMe"));
}

#[test]
fn the_example_config_is_valid_and_the_default_is_off() {
    let c = pulse_explain::config::parse(pulse_explain::config::EXAMPLE).unwrap();
    assert_eq!(c.hard_cap, pulse_explain::config::HardCap::Off);
    assert_eq!((c.timeout_secs, c.memory_mib), (120, 4096));
}

fn cargo_tree(args: &[&str]) -> String {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(cargo)
        .args(["tree", "--offline", "--prefix", "none", "--edges", "normal"])
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_front_ends_do_not_depend_on_explain_and_explain_has_no_network_crate() {
    for pkg in ["pulse-gui", "pulse-tui", "pulse-core", "pulse-scene"] {
        assert!(!cargo_tree(&["-p", pkg]).contains("pulse-explain"), "{pkg}");
    }
    let default_pulse = cargo_tree(&["-p", "pulse"]);
    assert!(
        !default_pulse.contains("pulse-explain"),
        "default build of pulse"
    );
    let with = cargo_tree(&["-p", "pulse", "--features", "explain"]);
    assert!(with.contains("pulse-explain"), "the feature turns it on");

    let own = cargo_tree(&["-p", "pulse-explain"]);
    let network = [
        "reqwest",
        "hyper",
        "ureq",
        "curl",
        "isahc",
        "surf",
        "attohttpc",
        "h2 ",
        "http ",
        "tokio",
        "async-std",
        "native-tls",
        "rustls",
        "openssl",
        "socket2",
        "tungstenite",
        "mio ",
    ];
    for n in network {
        assert!(
            !own.lines().any(|l| l.starts_with(n)),
            "network crate {n} in pulse-explain: {own}"
        );
    }
}
