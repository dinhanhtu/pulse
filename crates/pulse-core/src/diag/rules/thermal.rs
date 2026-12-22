//! FR-008: thermal throttling. The counters only rise, so "now" is a rise inside the last
//! `THROTTLE_WINDOW_SAMPLES` intervals, not a level.

use super::table::{THROTTLE_CRIT_MS_PER_10S, THROTTLE_WINDOW_SAMPLES};
use super::{Raw, Window};
use crate::diag::finding::{Evidence, Severity};

pub fn rule(w: &Window) -> Raw {
    let seen: Vec<_> = w
        .last(THROTTLE_WINDOW_SAMPLES + 1)
        .map(|s| s.throttle.ok().copied())
        .collect();
    let (Some(Some(last)), Some(Some(first))) = (seen.last(), seen.first()) else {
        return Raw::default();
    };
    if seen.len() < 2 || seen.iter().any(Option::is_none) {
        return Raw::default();
    }
    let events = last.count.saturating_sub(first.count);
    if events == 0 {
        return Raw::quiet();
    }
    let secs = w
        .last(THROTTLE_WINDOW_SAMPLES + 1)
        .next()
        .zip(w.cur())
        .and_then(|(a, b)| b.at.checked_duration_since(a.at))
        .map_or(0.0, |d| d.as_secs_f32())
        .max(f32::EPSILON);
    let ms_per_10s = last.time_ms.saturating_sub(first.time_ms) as f32 * 10.0 / secs;
    let level = if ms_per_10s >= THROTTLE_CRIT_MS_PER_10S {
        Severity::Critical
    } else {
        Severity::Warning
    };
    Raw {
        level: Some(level),
        evidence: vec![Evidence::Throttle { events, ms_per_10s }],
        ..Raw::default()
    }
}
