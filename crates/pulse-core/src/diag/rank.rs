//! FR-018: severity first, then the fixed rule priority, then who was raised first. Never by value,
//! so two findings of the same severity do not swap places as their numbers wobble.

use super::finding::Finding;

pub fn rank(findings: &mut [Finding]) {
    findings.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.kind.priority().cmp(&b.kind.priority()))
            .then(a.raised_at_sample.cmp(&b.raised_at_sample))
    });
}
