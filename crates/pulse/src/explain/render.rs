//! The findings as plain text, from the same rows the card draws.

use pulse_core::diag::Diagnosis;
use pulse_scene::why::{why_model, why_rows};

pub fn findings(d: &Diagnosis) -> String {
    let m = why_model(d);
    let mut out = format!("{}\n", m.headline);
    for row in why_rows(d) {
        out.push_str(&format!(
            "\n{}: {}\n  {}\n",
            row.word, row.title, row.sentence
        ));
        for line in &row.evidence {
            out.push_str(&format!("  - {line}\n"));
        }
        if let Some(who) = &row.who {
            out.push_str(&format!("  Mostly: {who}\n"));
        }
    }
    if let Some(line) = &m.unavailable_line {
        out.push_str(&format!("\n{line}\n"));
    }
    out
}

/// Anything but an explicit yes is a no.
pub fn is_yes(answer: &str) -> bool {
    matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

#[cfg(test)]
mod tests;
