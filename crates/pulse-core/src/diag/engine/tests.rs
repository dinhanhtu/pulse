use super::*;
use crate::diag::avail::Avail;
use crate::diag::finding::Severity::*;
use crate::diag::testkit::*;
use crate::diag::types::*;

pub(super) fn run(d: &mut Diagnoser, v: Vec<DiagSample>) -> Vec<Diagnosis> {
    v.into_iter().map(|s| d.push(s)).collect()
}

pub(super) fn mem(i: u32, s: &mut DiagSample, some: f32) {
    s.psi = Avail::Ok(SysPsi {
        memory: psi(some, Some(1.0)),
        ..Default::default()
    });
    s.vm = Avail::Ok(VmCounters {
        pswpout: count(i, 400.0),
        ..Default::default()
    });
}

#[test]
fn the_first_sample_says_checking_and_raises_nothing() {
    let c = Clock::new();
    let d = Diagnoser::default().push(c.calm(0));
    assert!(!d.ready && d.findings.is_empty() && d.calm.is_none());
    assert_eq!(d.samples, 1);
}

#[test]
fn memory_pressure_with_swap_shows_after_three_samples_with_both_numbers() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(3, |i, s| mem(i, s, 38.0)),
    );
    assert!(
        out[1].findings.is_empty(),
        "two samples are one interval: the streak is not long enough"
    );
    let f = &out[2].findings[0];
    assert_eq!(f.kind, FindingKind::MemoryPressure);
    assert!(f.severity >= Warning);
    assert!(
        f.evidence
            .iter()
            .any(|e| matches!(e, Evidence::Psi { some10, .. } if *some10 == 38.0))
    );
    assert!(
        f.evidence
            .iter()
            .any(|e| matches!(e, Evidence::Swap { out_pps, .. } if *out_pps > 100.0))
    );
}

#[test]
fn two_causes_are_ordered_by_severity_then_fixed_priority_not_by_value() {
    let c = Clock::new();
    let both = c.series(4, |i, s| {
        mem(i, s, 38.0);
        s.throttle = Avail::Ok(Throttle {
            count: u64::from(i) * 9,
            time_ms: u64::from(i) * 50,
        });
    });
    let out = run(&mut Diagnoser::default(), both);
    let kinds: Vec<_> = out[3].findings.iter().map(|f| f.kind).collect();
    assert_eq!(
        kinds,
        [FindingKind::MemoryPressure, FindingKind::ThermalThrottle]
    );

    // Same severity: io ranks above cpu even though cpu's number is larger, and swapping the
    // numbers does not reorder them.
    let tie = |cpu, io| {
        let v = c.series(4, |_, s| {
            s.psi = Avail::Ok(SysPsi {
                cpu: psi(cpu, None),
                io: psi(io, None),
                ..Default::default()
            })
        });
        run(&mut Diagnoser::default(), v)
            .pop()
            .unwrap()
            .findings
            .iter()
            .map(|f| f.kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        tie(45.0, 11.0),
        [FindingKind::IoPressure, FindingKind::CpuPressure]
    );
    assert_eq!(
        tie(21.0, 29.0),
        [FindingKind::IoPressure, FindingKind::CpuPressure]
    );
}

#[test]
fn sixty_samples_alternating_around_the_threshold_change_the_list_at_most_twice() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(60, |i, s| {
            s.psi = Avail::Ok(SysPsi {
                cpu: psi(if i % 3 == 2 { 12.0 } else { 25.0 }, None),
                ..Default::default()
            });
        }),
    );
    let shape = |d: &Diagnosis| {
        d.findings
            .iter()
            .map(|f| (f.kind, f.severity))
            .collect::<Vec<_>>()
    };
    let changes = out
        .windows(2)
        .filter(|w| shape(&w[0]) != shape(&w[1]))
        .count();
    assert!(changes <= 2, "{changes} visible changes");
}

#[test]
fn a_finding_clears_four_samples_after_the_pressure_goes_and_keeps_its_raise_time() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(12, |i, s| {
            s.psi = Avail::Ok(SysPsi {
                cpu: psi(if i < 5 { 40.0 } else { 2.0 }, None),
                ..Default::default()
            })
        }),
    );
    assert_eq!(out[2].findings[0].raised_at_sample, 3);
    assert_eq!(
        out[4].findings[0].raised_at_sample, 3,
        "the raise time does not move"
    );
    assert!(!out[7].findings.is_empty(), "three quiet samples");
    assert!(out[8].findings.is_empty(), "the fourth clears it");
}

#[test]
fn calm_needs_two_samples_and_shows_the_three_pressures() {
    let c = Clock::new();
    let out = run(
        &mut Diagnoser::default(),
        c.series(2, |_, s| {
            s.psi = Avail::Ok(SysPsi {
                cpu: psi(1.5, None),
                memory: psi(0.5, None),
                io: psi(0.25, None),
            })
        }),
    );
    assert!(out[0].calm.is_none());
    let calm = out[1].calm.unwrap();
    assert_eq!(
        (calm.cpu_some10, calm.memory_some10, calm.io_some10),
        (1.5, 0.5, 0.25)
    );
}
