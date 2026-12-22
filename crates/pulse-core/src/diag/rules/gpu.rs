//! FR-013: amdgpu busy percent; for i915 and xe only the clock exists, so it is worded as a clock.

use super::table::{CLEAR_SHARE, GPU_BUSY_PCT, GPU_CLOCK_SHARE};
use super::{Raw, Window};
use crate::diag::finding::{Evidence, Severity};
use crate::diag::types::GpuDriver;

pub fn rule(w: &Window) -> Raw {
    let Some(g) = w.cur().and_then(|s| s.gpu.ok()) else {
        return Raw::default();
    };
    let (share, entry, level) = match (g.driver, g.busy_pct, g.cur_mhz, g.max_mhz) {
        (GpuDriver::Amdgpu, Some(b), ..) => (b, GPU_BUSY_PCT, Severity::Warning),
        (_, _, Some(c), Some(m)) if m > 0 => (c as f32 / m as f32, GPU_CLOCK_SHARE, Severity::Info),
        _ => return Raw::default(),
    };
    let mut raw = Raw {
        below_clear: share < entry * CLEAR_SHARE,
        ..Raw::default()
    };
    if share >= entry {
        raw.level = Some(level);
        raw.evidence.push(Evidence::Gpu {
            driver: g.driver,
            busy_pct: g.busy_pct,
            cur_mhz: g.cur_mhz,
            max_mhz: g.max_mhz,
        });
    }
    raw
}
