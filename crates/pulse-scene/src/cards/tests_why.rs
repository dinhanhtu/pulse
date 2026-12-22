use std::sync::Arc;

use pulse_core::Snapshot;
use pulse_core::diag::types::{Drivers, Module};
use pulse_core::diag::{Diagnosis, Evidence, Finding, FindingKind, Severity, Source};
use pulse_core::fold::{CardId, FoldState};
use pulse_core::theme::Token;

use super::tests::{hist, snap};
use super::*;

fn with(diag: Option<Diagnosis>, open: bool) -> CardModel {
    let s = Snapshot {
        diag: diag.map(Arc::new),
        ..snap()
    };
    let mut fold = FoldState::default();
    if open {
        fold.toggle_card(CardId::Why);
    }
    cards(&s, &hist(&s), &fold).pop().unwrap()
}

fn finding(severity: Severity) -> Finding {
    Finding {
        kind: FindingKind::MemoryPressure,
        severity,
        evidence: vec![Evidence::Psi {
            some10: 38.0,
            full10: None,
        }],
        unit: None,
        process: None,
        raised_at_sample: 3,
    }
}

fn ready(findings: Vec<Finding>) -> Diagnosis {
    Diagnosis {
        ready: true,
        samples: 5,
        findings,
        ..Diagnosis::default()
    }
}

#[test]
fn folded_it_is_a_closed_card_that_asks_to_be_opened() {
    // The sampler sends nothing while it is folded, so no diagnosis must be needed here.
    let c = with(None, false);
    assert_eq!((c.id, c.title.as_str()), (CardId::Why, "Why slow?"));
    assert_eq!(c.value, "Open to check");
    assert!(!c.expanded && c.detail.is_empty() && c.chart.is_none());
}

#[test]
fn open_before_the_first_diagnosis_it_says_it_is_checking() {
    let c = with(None, true);
    assert_eq!(c.value, "Checking...");
    assert!(c.expanded);
}

#[test]
fn a_finding_is_a_word_a_sentence_and_its_numbers_with_a_tone_only_on_the_word() {
    let c = with(Some(ready(vec![finding(Severity::Warning)])), true);
    assert_eq!(c.value, "Slow: memory");
    let labels: Vec<_> = c.detail.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Memory",
            "Programs are waiting for memory.",
            "Waiting 38% of the time"
        ]
    );
    assert_eq!(
        (c.detail[0].value.as_str(), c.detail[0].tone),
        ("Slow", Some(Token::Warn))
    );
    assert!(
        c.detail[1..]
            .iter()
            .all(|r| r.value.is_empty() && r.tone.is_none())
    );
}

#[test]
fn the_three_severities_have_three_words_and_only_two_colours() {
    let tone = |s| with(Some(ready(vec![finding(s)])), true).detail[0].tone;
    assert_eq!(tone(Severity::Info), None);
    assert_eq!(tone(Severity::Warning), Some(Token::Warn));
    assert_eq!(tone(Severity::Critical), Some(Token::Crit));
}

#[test]
fn the_notes_follow_the_findings_in_a_fixed_order() {
    let mut d = ready(vec![finding(Severity::Critical)]);
    d.unavailable = vec![Source::Gpu];
    d.step_secs = Some(5.0);
    d.drivers = Some(Arc::new(Drivers {
        modules: vec![Module {
            name: "mod-a".into(),
            version: None,
            used_by: 2,
        }],
    }));
    let c = with(Some(d), true);
    let labels: Vec<_> = c.detail.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(
        &labels[3..],
        [
            "Not available here: GPU",
            "Findings clear about 20 s after the cause ends.",
            "Drivers",
            "mod-a"
        ]
    );
    assert_eq!(c.detail[5].value, "1");
}

#[test]
fn the_calm_card_lists_its_three_waits_and_no_finding_rows() {
    let mut d = ready(vec![]);
    d.calm = Some(pulse_core::diag::CalmFacts {
        cpu_some10: 1.0,
        memory_some10: 0.0,
        io_some10: 0.0,
    });
    let c = with(Some(d), true);
    assert_eq!(c.value, "Nothing is slowing this PC right now");
    assert_eq!(c.detail.len(), 3);
    assert_eq!(c.detail[0].value, "1.0%");
}

#[test]
fn more_findings_than_shown_are_counted_in_a_note() {
    let many = (0..5).map(|_| finding(Severity::Info)).collect();
    let c = with(Some(ready(many)), true);
    assert_eq!(c.detail.last().unwrap().label, "2 more findings not shown");
}
