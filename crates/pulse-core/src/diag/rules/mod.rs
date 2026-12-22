//! One function per rule. Each reads the window and returns a raw verdict for the newest sample;
//! raising, clearing and ranking are the engine's job (hysteresis.rs, rank.rs).

mod cpu;
mod disk;
mod gpu;
mod heldback;
mod io;
mod irq;
mod memory;
pub mod table;
mod thermal;
mod window;

pub use window::Window;

use super::finding::{Evidence, FindingKind, Severity};
use crate::procs::UnitPath;

pub type Culprit = (UnitPath, Option<String>);

/// What one rule says about the newest sample.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Raw {
    /// `None`: under the entry threshold, or not judgeable.
    pub level: Option<Severity>,
    /// Under `CLEAR_SHARE` of the entry threshold: counts toward clearing. A value between the two
    /// holds the state, and so does a source that could not be read.
    pub below_clear: bool,
    pub evidence: Vec<Evidence>,
    pub culprit: Option<Culprit>,
}

impl Raw {
    /// Judged and quiet.
    pub fn quiet() -> Self {
        Self {
            below_clear: true,
            ..Self::default()
        }
    }

    /// `value` against `(warn, crit)`; clear below `CLEAR_SHARE` of `warn`.
    pub fn graded(value: f32, (warn, crit): (f32, f32)) -> Self {
        let level = if value >= crit {
            Some(Severity::Critical)
        } else if value >= warn {
            Some(Severity::Warning)
        } else {
            None
        };
        Self {
            level,
            below_clear: value < warn * table::CLEAR_SHARE,
            ..Self::default()
        }
    }
}

pub fn evaluate(w: &Window) -> Vec<(FindingKind, Raw)> {
    vec![
        (FindingKind::MemoryPressure, memory::rule(w)),
        (FindingKind::IoPressure, io::rule(w)),
        (FindingKind::CpuPressure, cpu::rule(w)),
        (FindingKind::ThermalThrottle, thermal::rule(w)),
        (FindingKind::DiskLatency, disk::rule(w)),
        (FindingKind::InterruptLoad, irq::rule(w)),
        (FindingKind::GpuBusy, gpu::rule(w)),
        (FindingKind::CpuHeldBack, heldback::rule(w)),
    ]
}

/// The probe of one resource in the newest sample, as the unit and process name to show.
pub(super) fn culprit(w: &Window, r: super::types::Resource) -> Option<Culprit> {
    let probes = w.cur()?.culprits.ok()?;
    let p = probes.iter().find(|p| p.resource == r)?;
    Some((p.unit.clone(), p.top.as_ref().map(|t| t.comm.clone())))
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_hw;
#[cfg(test)]
mod tests_irq;
