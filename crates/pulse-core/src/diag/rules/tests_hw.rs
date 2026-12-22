use super::tests::win;
use super::*;
use crate::diag::avail::Avail;
use crate::diag::finding::{Evidence, HeldBackReason, Severity::*};
use crate::diag::testkit::*;
use crate::diag::types::*;

fn disk(ios: u64, ticks: u64, in_flight: u32) -> Avail<Vec<BlockStat>> {
    Avail::Ok(vec![BlockStat {
        dev: "blk0".into(),
        class: DeviceClass::Sata,
        ios,
        ticks_ms: ticks,
        io_ticks_ms: 0,
        in_flight,
        nr_requests: 64,
    }])
}

#[test]
fn disk_wait_is_ticks_over_ios_and_needs_five_ios_a_second() {
    let c = Clock::new();
    let at = |ios: u64, ticks: u64| {
        super::disk::rule(&win(c.series(2, |i, s| {
            s.blocks = disk(u64::from(i) * ios, u64::from(i) * ticks, 1)
        })))
        .level
    };
    assert_eq!(at(500, 30_000), Some(Warning), "60 ms");
    assert_eq!(at(500, 125_000), Some(Critical), "250 ms");
    assert_eq!(at(500, 10_000), None, "20 ms");
    assert_eq!(at(20, 20_000), None, "4 IO/s is too few to average over");
}

#[test]
fn a_nearly_full_queue_is_a_warning_even_when_wait_is_fine() {
    let c = Clock::new();
    let w = win(c.series(2, |i, s| {
        s.blocks = disk(u64::from(i) * 500, u64::from(i) * 500, 60)
    }));
    assert_eq!(super::disk::rule(&w).level, Some(Warning));
    let idle = win(c.series(2, |i, s| s.blocks = disk(u64::from(i), 0, 1)));
    assert!(super::disk::rule(&idle).below_clear);
}

#[test]
fn a_device_that_appears_between_samples_is_not_judged() {
    let c = Clock::new();
    let w = win(c.series(2, |i, s| {
        if i == 1 {
            s.blocks = disk(500, 500_000, 1);
        } else {
            s.blocks = Avail::Ok(Vec::new());
        }
    }));
    assert!(super::disk::rule(&w).level.is_none());
}

#[test]
fn throttle_events_in_three_samples_raise_and_the_time_grades() {
    let c = Clock::new();
    let at = |ms_per_sample: u64| {
        super::thermal::rule(&win(c.series(4, |i, s| {
            s.throttle = Avail::Ok(Throttle {
                count: u64::from(i) * 13,
                time_ms: u64::from(i) * ms_per_sample,
            })
        })))
    };
    let warn = at(100);
    assert_eq!(warn.level, Some(Warning));
    assert!(matches!(
        warn.evidence[..],
        [Evidence::Throttle { events: 39, .. }]
    ));
    assert_eq!(at(4000).level, Some(Critical), "8000 ms per 10 s");
}

#[test]
fn throttle_that_stopped_rising_is_quiet_once_it_leaves_the_window() {
    let c = Clock::new();
    let w = win(c.series(5, |i, s| {
        s.throttle = Avail::Ok(Throttle {
            count: u64::from(i.min(1)) * 7,
            time_ms: 0,
        })
    }));
    let r = super::thermal::rule(&w);
    assert!(r.level.is_none() && r.below_clear);
}

#[test]
fn held_back_needs_a_busy_cpu_and_names_the_first_reason() {
    let c = Clock::new();
    let at = |busy: Option<f32>, f: fn(&mut FreqFacts)| {
        super::heldback::rule(&win(c.series(3, |_, s| {
            s.cpu_busy_pct = busy;
            if let Avail::Ok(x) = &mut s.freq {
                f(x);
            }
        })))
    };
    let reason = |r: Raw| match r.evidence.first() {
        Some(Evidence::HeldBack { reason, .. }) => Some(*reason),
        _ => None,
    };
    assert_eq!(
        reason(at(Some(90.0), |f| f.governor = "powersave".into())),
        Some(HeldBackReason::Governor)
    );
    assert_eq!(
        reason(at(Some(90.0), |f| f.max_khz = 1_500_000)),
        Some(HeldBackReason::ScalingMax)
    );
    assert_eq!(
        reason(at(Some(90.0), |f| f.no_turbo = Some(true))),
        Some(HeldBackReason::NoTurbo)
    );
    assert_eq!(
        reason(at(Some(90.0), |f| f.boost = Some(false))),
        Some(HeldBackReason::BoostOff)
    );
    assert_eq!(
        reason(at(Some(90.0), |_| {})),
        None,
        "nothing holds it back"
    );
    let idle = at(Some(10.0), |f| f.governor = "powersave".into());
    assert!(
        idle.level.is_none() && idle.below_clear,
        "an idle CPU at a low clock is correct"
    );
    assert_eq!(
        at(None, |f| f.governor = "powersave".into()),
        Raw::default(),
        "busy unknown: no judgement"
    );
}
