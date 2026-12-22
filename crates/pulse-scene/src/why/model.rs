//! `why_model`: a `Diagnosis` as text. The only function that decides what the card says.

use pulse_core::diag::hysteresis::CLEAR_AFTER;
use pulse_core::diag::{Diagnosis, Severity, Source};

use super::{SHOWN, evidence, sentences};
use crate::format::percent;

/// Drivers listed in the open card; the count covers all of them.
const DRIVER_LINES: usize = 6;
/// Spacing above which the card explains why a finding takes longer to clear; below it the
/// difference from the 2 s floor is timer jitter.
const LONG_STEP_SECS: f32 = 2.5;
const SOURCE_COUNT: usize = 8;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WhyRow {
    pub severity: Option<Severity>,
    pub word: &'static str,
    pub title: String,
    pub sentence: &'static str,
    pub evidence: Vec<String>,
    pub who: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WhyModel {
    pub headline: String,
    /// The worst severity among the findings, for the card's accent.
    pub severity: Option<Severity>,
    pub rows: Vec<WhyRow>,
    /// Findings listed beyond the ones shown.
    pub hidden: usize,
    pub calm: Vec<(String, String)>,
    pub unavailable_line: Option<String>,
    pub drivers: Option<(usize, Vec<(String, String)>)>,
    pub help: Option<String>,
}

/// One row per finding, all of them: the card shows the first `SHOWN`, `pulse explain` prints
/// every one, so both say the same words.
pub fn why_rows(d: &Diagnosis) -> Vec<WhyRow> {
    d.findings
        .iter()
        .map(|f| WhyRow {
            severity: Some(f.severity),
            word: sentences::severity_word(f.severity),
            title: sentences::title(f.kind).to_owned(),
            sentence: sentences::sentence(f.kind),
            evidence: evidence::lines(f),
            who: evidence::who(f),
        })
        .collect()
}

pub fn why_model(d: &Diagnosis) -> WhyModel {
    let mut m = WhyModel {
        headline: headline(d),
        severity: d.findings.first().map(|f| f.severity),
        hidden: d.findings.len().saturating_sub(SHOWN),
        unavailable_line: unavailable_line(&d.unavailable),
        help: help(d),
        ..WhyModel::default()
    };
    m.rows = why_rows(d).into_iter().take(SHOWN).collect();
    if let Some(c) = &d.calm {
        m.calm = vec![
            ("Waiting for CPU".to_owned(), percent(c.cpu_some10)),
            ("Waiting for memory".to_owned(), percent(c.memory_some10)),
            ("Waiting for disk".to_owned(), percent(c.io_some10)),
        ];
    }
    m.drivers = d.drivers.as_ref().map(|dr| {
        let mut all: Vec<_> = dr.modules.iter().collect();
        all.sort_by(|a, b| b.used_by.cmp(&a.used_by).then_with(|| a.name.cmp(&b.name)));
        let lines = all.iter().take(DRIVER_LINES).map(|mo| {
            let name = mo
                .version
                .as_ref()
                .map_or(mo.name.clone(), |v| format!("{} {v}", mo.name));
            (name, format!("used by {}", mo.used_by))
        });
        (all.len(), lines.collect())
    });
    m
}

fn headline(d: &Diagnosis) -> String {
    if !d.ready {
        return "Checking...".to_owned();
    }
    if let Some(f) = d.findings.first() {
        return format!(
            "{}: {}",
            sentences::severity_word(f.severity),
            sentences::noun(f.kind)
        );
    }
    if d.calm.is_some() {
        "Nothing is slowing this PC right now".to_owned()
    } else if d.unavailable.len() >= SOURCE_COUNT {
        "No data available".to_owned()
    } else {
        "Nothing found".to_owned()
    }
}

fn unavailable_line(missing: &[Source]) -> Option<String> {
    if missing.is_empty() {
        return None;
    }
    let names: Vec<_> = missing.iter().map(|s| sentences::source(*s)).collect();
    Some(format!("Not available here: {}", names.join(", ")))
}

/// The engine clears after a fixed number of samples, so a long interval stretches the wait.
fn help(d: &Diagnosis) -> Option<String> {
    let step = d.step_secs.filter(|s| *s > LONG_STEP_SECS)?;
    Some(format!(
        "Findings clear about {} s after the cause ends.",
        (f32::from(CLEAR_AFTER) * step).round()
    ))
}
