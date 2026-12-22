//! `/sys/class/drm/card*`: amdgpu has a busy percentage, i915 only a clock. Nothing else is read.

use std::path::Path;

use super::{num, text};
use crate::diag::avail::{Avail, Source};
use crate::diag::types::{GpuDriver, GpuFacts};

fn card(dir: &Path) -> Option<GpuFacts> {
    let uevent = text(&dir.join("device/uevent"))?;
    let driver = uevent.lines().find_map(|l| l.strip_prefix("DRIVER="))?;
    match driver {
        "amdgpu" => Some(GpuFacts {
            driver: GpuDriver::Amdgpu,
            busy_pct: Some(num(&dir.join("device/gpu_busy_percent"))?),
            cur_mhz: None,
            max_mhz: None,
        }),
        "i915" => Some(GpuFacts {
            driver: GpuDriver::I915,
            busy_pct: None,
            cur_mhz: num(&dir.join("gt/gt0/rps_cur_freq_mhz")),
            max_mhz: num(&dir.join("gt/gt0/rps_max_freq_mhz")),
        }),
        "xe" => Some(GpuFacts {
            driver: GpuDriver::Xe,
            busy_pct: None,
            cur_mhz: num(&dir.join("device/tile0/gt0/freq0/cur_freq")),
            max_mhz: num(&dir.join("device/tile0/gt0/freq0/max_freq")),
        }),
        _ => None,
    }
}

/// The first card of a supported driver; `Unavailable` also covers "no such GPU".
pub fn read(sys: &Path) -> Avail<GpuFacts> {
    let mut cards: Vec<_> = std::fs::read_dir(sys.join("class/drm"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().is_some_and(|n| {
                n.to_string_lossy()
                    .strip_prefix("card")
                    .is_some_and(|d| d.chars().all(|c| c.is_ascii_digit()))
            })
        })
        .collect();
    cards.sort();
    Avail::of(Source::Gpu, cards.iter().find_map(|c| card(c)))
}
