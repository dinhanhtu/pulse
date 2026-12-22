//! The "Why slow?" card. Folded it costs nothing: the sampler sends no diagnosis then, and the
//! card only asks to be opened. Open, its rows are the `WhyModel` flattened (FR-027).

use pulse_core::Snapshot;
use pulse_core::diag::{Diagnosis, Severity};
use pulse_core::fold::CardId;
use pulse_core::theme::Token;

use super::card;
use crate::model::{CardModel, DetailRow};
use crate::why::{WhyModel, why_model};

pub(super) fn why_card(snap: &Snapshot, open: bool) -> CardModel {
    let mut c = card(
        CardId::Why,
        "Why slow?",
        Token::AccentCpu,
        "Open to check".to_owned(),
        "pressure, heat, limits".to_owned(),
    );
    if open {
        let m = why_model(snap.diag.as_deref().unwrap_or(&Diagnosis::default()));
        c.value = m.headline;
        c.accent = tone(m.severity).unwrap_or(Token::AccentCpu);
    }
    c
}

/// Only used for an open card, so a folded one formats nothing.
pub(super) fn rows(snap: &Snapshot) -> Vec<DetailRow> {
    let m = why_model(snap.diag.as_deref().unwrap_or(&Diagnosis::default()));
    flatten(&m)
}

fn pair(label: &str, value: &str, tone: Option<Token>) -> DetailRow {
    DetailRow {
        label: label.to_owned(),
        value: value.to_owned(),
        chart: None,
        tone,
    }
}

fn note(text: &str) -> DetailRow {
    pair(text, "", None)
}

fn flatten(m: &WhyModel) -> Vec<DetailRow> {
    let mut out = Vec::new();
    for r in &m.rows {
        out.push(pair(&r.title, r.word, tone(r.severity)));
        out.push(note(r.sentence));
        out.extend(r.evidence.iter().map(|e| note(e)));
        out.extend(r.who.iter().map(|w| note(w)));
    }
    if m.hidden > 0 {
        out.push(note(&format!("{} more findings not shown", m.hidden)));
    }
    out.extend(m.calm.iter().map(|(l, v)| pair(l, v, None)));
    out.extend(m.unavailable_line.iter().map(|l| note(l)));
    out.extend(m.help.iter().map(|l| note(l)));
    if let Some((count, lines)) = &m.drivers {
        out.push(pair("Drivers", &count.to_string(), None));
        out.extend(lines.iter().map(|(l, v)| pair(l, v, None)));
    }
    out
}

/// Info has a word but no colour, so only the two real warnings are coloured.
fn tone(s: Option<Severity>) -> Option<Token> {
    match s {
        Some(Severity::Critical) => Some(Token::Crit),
        Some(Severity::Warning) => Some(Token::Warn),
        _ => None,
    }
}
