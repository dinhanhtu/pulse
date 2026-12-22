use super::tests::{mem, run};
use super::*;
use crate::diag::avail::Avail;
use crate::diag::testkit::*;
use crate::diag::types::*;

#[test]
fn a_missing_needed_source_never_shows_calm_and_names_itself() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(3, |_, s| s.throttle = Avail::Unavailable(Source::Throttle)),
    );
    assert!(out[2].calm.is_none() && out[2].findings.is_empty());
    assert!(out[2].unavailable.contains(&Source::Throttle));
}

#[test]
fn no_gpu_and_no_cgroup_pressure_do_not_block_calm() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(2, |_, s| s.culprits = Avail::Unavailable(Source::CgroupPsi)),
    );
    assert!(out[1].calm.is_some());
    assert_eq!(out[1].unavailable, [Source::Gpu, Source::CgroupPsi]);
}

#[test]
fn with_every_source_missing_there_is_no_finding_no_calm_and_everything_is_listed() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(4, |_, s| {
            *s = DiagSample {
                psi: Avail::Unavailable(Source::Psi),
                vm: Avail::Unavailable(Source::Vmstat),
                irq: Avail::Unavailable(Source::Interrupts),
                throttle: Avail::Unavailable(Source::Throttle),
                freq: Avail::Unavailable(Source::Cpufreq),
                blocks: Avail::Unavailable(Source::Blocks),
                gpu: Avail::Unavailable(Source::Gpu),
                culprits: Avail::Unavailable(Source::CgroupPsi),
                ..s.clone()
            };
        }),
    );
    let last = out.last().unwrap();
    assert!(last.findings.is_empty() && last.calm.is_none() && last.ready);
    assert_eq!(last.unavailable.len(), 8);
}

#[test]
fn the_culprit_is_kept_through_the_raise_and_moves_only_after_three_samples() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(8, |i, s| {
            mem(i, s, 40.0);
            let (u, p) = if i < 4 {
                ("/user.slice/app-sample.scope", "worker-a")
            } else {
                ("/system.slice/svc-a.service", "worker-b")
            };
            s.culprits = Avail::Ok(vec![probe(Resource::Memory, u, p)]);
        }),
    );
    let who = |d: &Diagnosis| d.findings[0].unit.as_ref().map(|u| u.name().to_string());
    assert_eq!(
        who(&out[2]).as_deref(),
        Some("app-sample.scope"),
        "named at the raise"
    );
    assert_eq!(
        who(&out[5]).as_deref(),
        Some("app-sample.scope"),
        "two samples for the new unit"
    );
    assert_eq!(who(&out[6]).as_deref(), Some("svc-a.service"));
    assert_eq!(out[6].findings[0].process.as_deref(), Some("worker-b"));
}

#[test]
fn identical_input_gives_identical_output_and_reset_returns_to_warm_up() {
    let c = Clock::new();
    let feed = || c.series(5, |i, s| mem(i, s, 38.0));
    let (mut a, mut b) = (Diagnoser::default(), Diagnoser::default());
    assert_eq!(run(&mut a, feed()), run(&mut b, feed()));
    a.reset();
    let after = a.push(c.calm(9));
    assert!(!after.ready && after.findings.is_empty());
    assert_eq!(after.samples, 1);
}

#[test]
fn hostile_numbers_and_a_zero_interval_do_not_panic_or_invent_rates() {
    let c = Clock::new();
    let same_instant = c.calm(1);
    let mut d = Diagnoser::default();
    d.push(same_instant.clone());
    let out = d.push(DiagSample {
        psi: Avail::Ok(SysPsi {
            cpu: psi(f32::NAN, Some(f32::INFINITY)),
            ..Default::default()
        }),
        vm: Avail::Ok(VmCounters {
            pswpout: u64::MAX,
            pgmajfault: u64::MAX,
            ..Default::default()
        }),
        irq: Avail::Ok(IrqCounters {
            total: u64::MAX,
            ..Default::default()
        }),
        ..same_instant
    });
    assert!(out.findings.is_empty());
}

#[test]
fn the_engine_source_has_no_io_and_no_clock() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/diag");
    for rel in [
        "engine.rs",
        "hysteresis.rs",
        "rank.rs",
        "rules/cpu.rs",
        "rules/memory.rs",
        "rules/io.rs",
        "rules/disk.rs",
        "rules/thermal.rs",
        "rules/heldback.rs",
        "rules/irq.rs",
        "rules/gpu.rs",
        "rules/window.rs",
        "rules/mod.rs",
    ] {
        let text = std::fs::read_to_string(dir.join(rel)).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap();
        for bad in [
            "Instant::now",
            "SystemTime",
            "std::fs",
            "std::env",
            "Command",
        ] {
            assert!(!code.contains(bad), "{rel} uses {bad}");
        }
    }
}

#[test]
fn the_spacing_of_the_last_two_samples_is_reported_for_the_interval_note() {
    let c = Clock::new();
    let out = run(&mut Diagnoser::default(), c.series(3, |_, _| {}));
    assert_eq!(out[0].step_secs, None, "one sample has no spacing");
    assert_eq!(out[1].step_secs, Some(STEP as f32));
    assert_eq!(out[2].step_secs, Some(STEP as f32));
}
