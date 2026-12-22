//! FR-008: the CPU is busy but not allowed its top speed. Silent while it is idle (an idle
//! governor at a low clock is correct).

use super::table::{BUSY_PCT, CLEAR_SHARE, THROTTLE_WINDOW_SAMPLES};
use super::{Raw, Window};
use crate::diag::finding::{Evidence, HeldBackReason, Severity};
use crate::diag::types::FreqFacts;

fn reason(f: &FreqFacts) -> Option<HeldBackReason> {
    if f.governor == "powersave" {
        Some(HeldBackReason::Governor)
    } else if f.max_khz < f.cpuinfo_max_khz {
        Some(HeldBackReason::ScalingMax)
    } else if f.no_turbo == Some(true) {
        Some(HeldBackReason::NoTurbo)
    } else if f.boost == Some(false) {
        Some(HeldBackReason::BoostOff)
    } else {
        None
    }
}

pub fn rule(w: &Window) -> Raw {
    let Some(f) = w.cur().and_then(|s| s.freq.ok()) else {
        return Raw::default();
    };
    let busy: Vec<f32> = w
        .last(THROTTLE_WINDOW_SAMPLES)
        .filter_map(|s| s.cpu_busy_pct)
        .collect();
    if busy.is_empty() {
        return Raw::default();
    }
    let mean = busy.iter().sum::<f32>() / busy.len() as f32;
    let why = reason(f);
    let mut raw = Raw {
        below_clear: why.is_none() || mean < BUSY_PCT * CLEAR_SHARE,
        ..Raw::default()
    };
    if let Some(reason) = why.filter(|_| mean >= BUSY_PCT) {
        raw.level = Some(Severity::Info);
        raw.evidence.push(Evidence::HeldBack {
            reason,
            cur_khz: f.cur_khz,
            max_khz: f.max_khz,
            governor: f.governor.clone(),
        });
    }
    raw
}
