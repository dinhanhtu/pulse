use super::*;
use crate::diag::avail::{Avail, Source};
use crate::diag::finding::{Evidence, Severity::*};
use crate::diag::testkit::*;
use crate::diag::types::*;

pub fn win(v: Vec<crate::diag::types::DiagSample>) -> Window {
    let mut w = Window::default();
    v.into_iter().for_each(|s| w.push(s));
    w
}

#[test]
fn cpu_pressure_grades_by_some_avg10() {
    let c = Clock::new();
    let at = |v: f32| {
        super::cpu::rule(&win(c.series(2, |_, s| {
            s.psi = Avail::Ok(SysPsi {
                cpu: psi(v, None),
                ..Default::default()
            })
        })))
    };
    assert_eq!(at(38.0).level, Some(Warning));
    assert_eq!(at(55.0).level, Some(Critical));
    assert_eq!((at(5.0).level, at(5.0).below_clear), (None, true));
    let band = at(16.0);
    assert_eq!(
        (band.level, band.below_clear),
        (None, false),
        "16 is under 20 but not under 14"
    );
}

#[test]
fn an_unreadable_pressure_file_judges_nothing_and_clears_nothing() {
    let c = Clock::new();
    let w = win(c.series(2, |_, s| s.psi = Avail::Unavailable(Source::Psi)));
    for r in [
        super::cpu::rule(&w),
        super::memory::rule(&w),
        super::io::rule(&w),
    ] {
        assert_eq!(r, Raw::default());
    }
}

#[test]
fn memory_merges_pressure_swap_reclaim_and_faults_into_one_verdict() {
    let c = Clock::new();
    let w = win(c.series(3, |i, s| {
        s.psi = Avail::Ok(SysPsi {
            memory: psi(38.0, Some(8.0)),
            ..Default::default()
        });
        s.vm = Avail::Ok(VmCounters {
            pswpout: count(i, 300.0),
            pgmajfault: count(i, 250.0),
            allocstall: count(i, 2.0),
            pgscan_direct: count(i, 900.0),
            ..Default::default()
        });
    }));
    let r = super::memory::rule(&w);
    assert_eq!(r.level, Some(Critical));
    assert!(
        r.evidence
            .iter()
            .any(|e| matches!(e, Evidence::Psi { some10, full10: Some(_) } if *some10 == 38.0))
    );
    assert!(
        r.evidence
            .iter()
            .any(|e| matches!(e, Evidence::Swap { out_pps, .. } if (*out_pps - 300.0).abs() < 1.0))
    );
    assert!(
        r.evidence
            .iter()
            .any(|e| matches!(e, Evidence::Faults { .. }))
    );
    assert!(
        r.evidence
            .iter()
            .any(|e| matches!(e, Evidence::Reclaim { .. }))
    );
}

#[test]
fn full_pressure_alone_makes_memory_critical() {
    let c = Clock::new();
    let w = win(c.series(2, |_, s| {
        s.psi = Avail::Ok(SysPsi {
            memory: psi(12.0, Some(6.0)),
            ..Default::default()
        })
    }));
    assert_eq!(super::memory::rule(&w).level, Some(Critical));
}

#[test]
fn swapping_with_low_pressure_is_a_warning_and_low_rates_add_no_evidence() {
    let c = Clock::new();
    let swapping = win(c.series(2, |i, s| {
        s.vm = Avail::Ok(VmCounters {
            pswpin: count(i, 150.0),
            ..Default::default()
        })
    }));
    assert_eq!(super::memory::rule(&swapping).level, Some(Warning));
    let trickle = win(c.series(2, |i, s| {
        s.vm = Avail::Ok(VmCounters {
            pswpin: count(i, 10.0),
            ..Default::default()
        })
    }));
    let r = super::memory::rule(&trickle);
    assert!(r.level.is_none() && r.below_clear);
    assert!(
        !r.evidence
            .iter()
            .any(|e| matches!(e, Evidence::Swap { .. }))
    );
}

#[test]
fn a_counter_that_goes_backwards_is_no_change() {
    let c = Clock::new();
    let w = win(c.series(2, |i, s| {
        s.vm = Avail::Ok(VmCounters {
            pswpout: if i == 0 { 9_000_000 } else { 5 },
            ..Default::default()
        })
    }));
    assert!(super::memory::rule(&w).level.is_none());
}

#[test]
fn the_memory_verdict_names_the_unit_and_its_swap() {
    let c = Clock::new();
    let w = win(c.series(2, |_, s| {
        let mut p = probe(Resource::Memory, "/user.slice/app-sample.scope", "worker-a");
        p.unit_swap_bytes = Some(512 << 20);
        s.culprits = Avail::Ok(vec![
            p,
            probe(Resource::Cpu, "/system.slice/svc-a.service", "other"),
        ]);
    }));
    let r = super::memory::rule(&w);
    assert_eq!(
        r.culprit,
        Some((
            unit("/user.slice/app-sample.scope"),
            Some("worker-a".into())
        ))
    );
    assert!(
        r.evidence
            .iter()
            .any(|e| matches!(e, Evidence::UnitSwap { bytes } if *bytes == 512 << 20))
    );
}

#[test]
fn io_pressure_carries_the_slowest_device() {
    let c = Clock::new();
    let w = win(c.series(2, |i, s| {
        s.psi = Avail::Ok(SysPsi {
            io: psi(35.0, None),
            ..Default::default()
        });
        s.blocks = Avail::Ok(vec![BlockStat {
            dev: "blk0".into(),
            class: DeviceClass::Sata,
            ios: u64::from(i) * 500,
            ticks_ms: u64::from(i) * 30_000,
            io_ticks_ms: 0,
            in_flight: 4,
            nr_requests: 64,
        }]);
    }));
    let r = super::io::rule(&w);
    assert_eq!(r.level, Some(Critical));
    assert!(r.evidence.iter().any(|e| matches!(e, Evidence::Disk { dev, await_ms: Some(a), .. } if dev == "blk0" && (*a - 60.0).abs() < 0.5)));
}
