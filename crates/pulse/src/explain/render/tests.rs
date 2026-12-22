use pulse_core::diag::{Diagnosis, Evidence, Finding, FindingKind, Severity};

use super::*;

fn diagnosis(n: usize) -> Diagnosis {
    let finding = |i: usize| Finding {
        kind: FindingKind::MemoryPressure,
        severity: Severity::Warning,
        evidence: vec![Evidence::Psi {
            some10: 30.0 + i as f32,
            full10: None,
        }],
        unit: None,
        process: None,
        raised_at_sample: 3,
    };
    Diagnosis {
        ready: true,
        samples: 5,
        findings: (0..n).map(finding).collect(),
        ..Diagnosis::default()
    }
}

#[test]
fn every_finding_is_listed_not_only_the_three_the_card_shows() {
    let text = findings(&diagnosis(5));
    assert_eq!(
        text.lines().filter(|l| *l == "Slow: Memory").count(),
        5,
        "{text}"
    );
}

#[test]
fn no_findings_is_one_calm_line() {
    assert_eq!(findings(&diagnosis(0)), "Nothing found\n");
}

#[test]
fn only_an_explicit_yes_runs_the_model() {
    for yes in ["y", "Y", " yes \n", "YES"] {
        assert!(is_yes(yes), "{yes}");
    }
    for no in ["", "\n", "n", "no", "yep", "yes please", "ye"] {
        assert!(!is_yes(no), "{no}");
    }
}
