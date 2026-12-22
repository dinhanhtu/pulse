use pulse_core::diag::{Diagnosis, Evidence, Finding, FindingKind as K, Severity as S, Source};

use super::*;

pub(super) fn finding(kind: K, severity: S, evidence: Vec<Evidence>) -> Finding {
    Finding {
        kind,
        severity,
        evidence,
        unit: None,
        process: None,
        raised_at_sample: 3,
    }
}

pub(super) fn mem(severity: S) -> Finding {
    finding(
        K::MemoryPressure,
        severity,
        vec![Evidence::Psi {
            some10: 38.4,
            full10: Some(12.0),
        }],
    )
}

pub(super) fn ready(findings: Vec<Finding>) -> Diagnosis {
    Diagnosis {
        ready: true,
        samples: 5,
        step_secs: Some(2.0),
        findings,
        ..Diagnosis::default()
    }
}

#[test]
fn the_headline_follows_the_state_of_the_diagnosis() {
    let checking = Diagnosis {
        samples: 1,
        ..Diagnosis::default()
    };
    assert_eq!(why_model(&checking).headline, "Checking...");
    let calm = Diagnosis {
        calm: Some(pulse_core::diag::CalmFacts {
            cpu_some10: 1.0,
            memory_some10: 0.0,
            io_some10: 2.5,
        }),
        ..ready(vec![])
    };
    assert_eq!(
        why_model(&calm).headline,
        "Nothing is slowing this PC right now"
    );
    assert_eq!(why_model(&ready(vec![])).headline, "Nothing found");
    assert_eq!(
        why_model(&ready(vec![mem(S::Warning)])).headline,
        "Slow: memory"
    );
    assert_eq!(
        why_model(&ready(vec![mem(S::Critical)])).headline,
        "Very slow: memory"
    );
}

#[test]
fn the_calm_state_shows_its_three_figures_and_nothing_else_is_invented() {
    let calm = Diagnosis {
        calm: Some(pulse_core::diag::CalmFacts {
            cpu_some10: 1.0,
            memory_some10: 0.0,
            io_some10: 2.5,
        }),
        ..ready(vec![])
    };
    let m = why_model(&calm);
    assert_eq!(
        m.calm,
        [
            ("Waiting for CPU".to_owned(), "1.0%".to_owned()),
            ("Waiting for memory".to_owned(), "0.0%".to_owned()),
            ("Waiting for disk".to_owned(), "2.5%".to_owned()),
        ]
    );
    assert!(m.rows.is_empty() && m.unavailable_line.is_none());
}

#[test]
fn a_missing_source_says_nothing_found_and_names_what_could_not_be_checked() {
    let d = Diagnosis {
        unavailable: vec![Source::Psi, Source::Gpu],
        ..ready(vec![])
    };
    let m = why_model(&d);
    assert_eq!(m.headline, "Nothing found");
    assert_eq!(
        m.unavailable_line.as_deref(),
        Some("Not available here: pressure, GPU")
    );
    assert!(m.calm.is_empty());
}

#[test]
fn with_every_source_missing_the_card_says_there_is_no_data() {
    let all = vec![
        Source::Psi,
        Source::CgroupPsi,
        Source::Vmstat,
        Source::Interrupts,
        Source::Throttle,
        Source::Cpufreq,
        Source::Blocks,
        Source::Gpu,
    ];
    let m = why_model(&Diagnosis {
        unavailable: all,
        ..ready(vec![])
    });
    assert_eq!(m.headline, "No data available");
    assert!(m.unavailable_line.is_some());
}

#[test]
fn at_most_three_findings_are_shown_and_the_rest_are_counted() {
    let kinds = [
        K::MemoryPressure,
        K::IoPressure,
        K::CpuPressure,
        K::ThermalThrottle,
        K::DiskLatency,
    ];
    let m = why_model(&ready(
        kinds
            .iter()
            .map(|k| finding(*k, S::Warning, vec![]))
            .collect(),
    ));
    assert_eq!(m.rows.len(), SHOWN);
    assert_eq!(m.hidden, 2);
    assert_eq!(
        m.rows[0].title, "Memory",
        "the order is the engine's ranking"
    );
}

#[test]
fn every_row_has_a_severity_word_and_a_distinct_sentence() {
    let mut seen = Vec::new();
    for k in K::ALL {
        for s in [S::Info, S::Warning, S::Critical] {
            let m = why_model(&ready(vec![finding(k, s, vec![])]));
            let r = &m.rows[0];
            assert!(
                !r.word.is_empty() && !r.sentence.is_empty() && !r.title.is_empty(),
                "{k:?} {s:?}"
            );
            assert_eq!(r.severity, Some(s));
        }
        let sentence = why_model(&ready(vec![finding(k, S::Info, vec![])])).rows[0].sentence;
        assert!(!seen.contains(&sentence), "{k:?} repeats a sentence");
        seen.push(sentence);
    }
    assert_eq!(severity_word(S::Info), "Note");
    assert_eq!(severity_word(S::Warning), "Slow");
    assert_eq!(severity_word(S::Critical), "Very slow");
}
