//! FR-027 / TC-025: the open "Why slow?" card says the same thing in the window and in the
//! terminal: the same rows in the same order, the severity as a word, and the same colour on it.
#![cfg(all(feature = "gui", feature = "tui"))]

use std::sync::Arc;

use pulse_core::diag::{
    CalmFacts, Diagnosis, Evidence, Finding, FindingKind as K, Severity as S, Source,
};
use pulse_core::fold::{CardId, FoldState, ThemeChoice};
use pulse_core::procs::UnitPath;
use pulse_core::theme::{Token, palette};
use pulse_core::{History, Snapshot};
use pulse_scene::cards::cards;
use pulse_scene::model::CardModel;

mod parity_rig;
use parity_rig::{Texts, terminal_texts, window_texts};

fn finding(kind: K, severity: S, evidence: Vec<Evidence>) -> Finding {
    Finding {
        kind,
        severity,
        evidence,
        unit: None,
        process: None,
        raised_at_sample: 3,
    }
}

fn ready(findings: Vec<Finding>) -> Diagnosis {
    Diagnosis {
        ready: true,
        samples: 6,
        step_secs: Some(2.0),
        findings,
        ..Diagnosis::default()
    }
}

/// Calm; one warning with its culprit and a missing source at a 5 s interval; three severities.
fn fixtures() -> Vec<(&'static str, Diagnosis)> {
    let calm = Diagnosis {
        calm: Some(CalmFacts {
            cpu_some10: 1.0,
            memory_some10: 0.0,
            io_some10: 2.5,
        }),
        ..ready(vec![])
    };
    let mut mem = finding(
        K::MemoryPressure,
        S::Warning,
        vec![
            Evidence::Psi {
                some10: 38.0,
                full10: Some(12.0),
            },
            Evidence::Swap {
                in_pps: 10.0,
                out_pps: 402.0,
            },
        ],
    );
    mem.unit = Some(UnitPath::parse("/user.slice/app-sample.scope"));
    mem.process = Some("worker".into());
    let one = Diagnosis {
        unavailable: vec![Source::Gpu],
        step_secs: Some(5.0),
        ..ready(vec![mem])
    };
    let three = ready(vec![
        finding(
            K::ThermalThrottle,
            S::Critical,
            vec![Evidence::Throttle {
                events: 14,
                ms_per_10s: 900.0,
            }],
        ),
        finding(
            K::CpuPressure,
            S::Warning,
            vec![Evidence::Psi {
                some10: 55.0,
                full10: None,
            }],
        ),
        finding(K::InterruptLoad, S::Info, vec![]),
    ]);
    vec![
        ("calm", calm),
        ("one warning", one),
        ("three severities", three),
    ]
}

fn open_card(d: Diagnosis) -> CardModel {
    let snap = Snapshot {
        diag: Some(Arc::new(d)),
        ..Snapshot::default()
    };
    let mut fold = FoldState::default();
    fold.toggle_card(CardId::Why);
    let hist = History::new(300);
    cards(&snap, &hist, &fold)
        .pop()
        .expect("the Why card is always last")
}

/// The window keeps a sentence whole in its text; the terminal cuts it with an ellipsis where
/// its columns end. Either way it is the same row.
fn is(seen: &str, wanted: &str) -> bool {
    seen == wanted
        || seen
            .strip_suffix('\u{2026}')
            .is_some_and(|p| wanted.starts_with(p))
}

fn has(seen: &Texts, text: &str, colour: [u8; 3]) -> bool {
    seen.iter().any(|(t, c)| *c == colour && is(t, text))
}

fn order(seen: &Texts, wanted: &[String]) -> Vec<String> {
    seen.iter()
        .filter_map(|(t, _)| wanted.iter().find(|w| is(t, w)).cloned())
        .collect()
}

#[test]
fn both_front_ends_show_the_same_rows_words_and_colours() {
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        let pal = palette(theme);
        let tok = |t: Token| [pal.get(t).0, pal.get(t).1, pal.get(t).2];
        for (name, d) in fixtures() {
            let card = open_card(d);
            let models = [card.clone()];
            let win = window_texts(&models, &History::new(300), theme, true);
            let term = terminal_texts(&models, theme, true);
            let mut wanted = vec![card.value.clone()];
            for r in &card.detail {
                let (label_tone, value_tone) = (Token::TextDim, r.tone.unwrap_or(Token::Text));
                for (who, seen) in [("window", &win), ("terminal", &term)] {
                    assert!(
                        has(seen, r.label.trim(), tok(label_tone)),
                        "{who} {theme:?} {name}: {:?}",
                        r.label
                    );
                    if !r.value.is_empty() {
                        assert!(
                            has(seen, &r.value, tok(value_tone)),
                            "{who} {theme:?} {name}: {:?} in {value_tone:?}",
                            r.value
                        );
                    }
                }
                wanted.push(r.label.clone());
            }
            assert_eq!(
                order(&win, &wanted),
                order(&term, &wanted),
                "{theme:?} {name}: row order"
            );
        }
    }
}

#[test]
fn the_three_severities_are_three_words_with_two_colours() {
    let card = open_card(fixtures().pop().unwrap().1);
    let words: Vec<_> = card
        .detail
        .iter()
        .filter(|r| !r.value.is_empty())
        .map(|r| (r.value.as_str(), r.tone))
        .collect();
    assert_eq!(
        words,
        [
            ("Very slow", Some(Token::Crit)),
            ("Slow", Some(Token::Warn)),
            ("Note", None)
        ]
    );
}
