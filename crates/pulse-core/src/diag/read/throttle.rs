//! `/sys/devices/system/cpu/cpu*/thermal_throttle/*`: cumulative throttle events and time.

use std::path::Path;

use super::{cpu_dirs, num};
use crate::diag::avail::{Avail, Source};
use crate::diag::types::Throttle;

/// Core counters add up per cpu; package counters repeat on every cpu of the package, so the
/// largest one stands for them. Only deltas are used, so the absolute number is not meaningful.
pub fn read(sys: &Path) -> Avail<Throttle> {
    let (mut core, mut core_ms, mut pkg, mut pkg_ms) = (0u64, 0u64, 0u64, 0u64);
    let mut seen = false;
    for cpu in cpu_dirs(sys) {
        let d = cpu.join("thermal_throttle");
        let Some(c) = num::<u64>(&d.join("core_throttle_count")) else {
            continue;
        };
        seen = true;
        core += c;
        core_ms += num::<u64>(&d.join("core_throttle_total_time_ms")).unwrap_or(0);
        pkg = pkg.max(num::<u64>(&d.join("package_throttle_count")).unwrap_or(0));
        pkg_ms = pkg_ms.max(num::<u64>(&d.join("package_throttle_total_time_ms")).unwrap_or(0));
    }
    Avail::of(
        Source::Throttle,
        seen.then_some(Throttle {
            count: core + pkg,
            time_ms: core_ms.max(pkg_ms),
        }),
    )
}
