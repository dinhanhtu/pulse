use std::sync::Arc;

use pulse_core::diag::finding::HeldBackReason;
use pulse_core::diag::hysteresis::CLEAR_AFTER;
use pulse_core::diag::types::Module;
use pulse_core::diag::{Diagnosis, Drivers, Evidence, FindingKind as K, Severity as S};
use pulse_core::procs::UnitPath;

use super::*;

use super::tests::{finding, mem, ready};

#[test]
fn evidence_carries_the_numbers_a_person_can_check() {
    let f = finding(
        K::MemoryPressure,
        S::Warning,
        vec![
            Evidence::Psi {
                some10: 38.4,
                full10: Some(12.0),
            },
            Evidence::Swap {
                in_pps: 10.0,
                out_pps: 402.0,
            },
        ],
    );
    let r = &why_model(&ready(vec![f])).rows[0];
    assert_eq!(
        r.evidence,
        [
            "Waiting 38% of the time (all stuck 12%)",
            "Swapping 402 pages/s out, 10 in"
        ]
    );
    let held = finding(
        K::CpuHeldBack,
        S::Warning,
        vec![Evidence::HeldBack {
            reason: HeldBackReason::Governor,
            cur_khz: 800_000,
            max_khz: 3_000_000,
            governor: "powersave".into(),
        }],
    );
    assert_eq!(
        why_model(&ready(vec![held])).rows[0].evidence,
        ["Governor powersave holds the clock at 0.8 GHz"]
    );
}

#[test]
fn the_responsible_unit_and_process_are_named_and_the_root_is_not() {
    let mut f = mem(S::Warning);
    f.unit = Some(UnitPath::parse("/user.slice/app-sample.scope"));
    f.process = Some("worker".into());
    assert_eq!(
        why_model(&ready(vec![f.clone()])).rows[0].who.as_deref(),
        Some("Mostly app-sample.scope (worker)")
    );
    f.process = None;
    assert_eq!(
        why_model(&ready(vec![f.clone()])).rows[0].who.as_deref(),
        Some("Mostly app-sample.scope")
    );
    f.unit = Some(UnitPath::root());
    assert_eq!(why_model(&ready(vec![f])).rows[0].who, None);
}

#[test]
fn a_long_interval_gets_a_note_with_the_real_clearing_time() {
    let at = |s| Diagnosis {
        step_secs: Some(s),
        ..ready(vec![])
    };
    let help = why_model(&at(5.0)).help.expect("5 s samples need the note");
    assert_eq!(
        help,
        format!(
            "Findings clear about {} s after the cause ends.",
            u32::from(CLEAR_AFTER) * 5
        )
    );
    assert!(why_model(&at(2.0)).help.is_none());
    assert!(
        why_model(&at(2.05)).help.is_none(),
        "timer jitter is not a longer interval"
    );
    assert!(
        why_model(&Diagnosis {
            step_secs: None,
            ..ready(vec![])
        })
        .help
        .is_none()
    );
}

#[test]
fn the_driver_list_is_a_count_and_the_busiest_few() {
    let modules = (0..20u32)
        .map(|i| Module {
            name: format!("mod{i:02}"),
            version: (i == 19).then(|| "1.2".to_owned()),
            used_by: i,
        })
        .collect();
    let d = Diagnosis {
        drivers: Some(Arc::new(Drivers { modules })),
        ..ready(vec![])
    };
    let (count, lines) = why_model(&d).drivers.unwrap();
    assert_eq!(count, 20);
    assert_eq!(lines.len(), 6);
    assert_eq!(lines[0], ("mod19 1.2".to_owned(), "used by 19".to_owned()));
    assert!(why_model(&ready(vec![])).drivers.is_none());
}

#[test]
fn every_finding_has_a_row_and_the_card_shows_only_the_first_few() {
    let d = ready((0..5).map(|_| mem(S::Warning)).collect());
    let rows = why_rows(&d);
    assert_eq!(rows.len(), 5);
    let card = why_model(&d);
    assert_eq!(card.rows, rows[..SHOWN]);
    assert_eq!(card.hidden, 2);
    assert!(why_rows(&ready(vec![])).is_empty());
}
