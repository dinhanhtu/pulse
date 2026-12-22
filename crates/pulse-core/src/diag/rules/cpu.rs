//! FR-008: CPU pressure.

use super::table::CPU_PSI;
use super::{Raw, Window, culprit};
use crate::diag::finding::Evidence;
use crate::diag::types::Resource;

pub fn rule(w: &Window) -> Raw {
    let Some(p) = w.cur().and_then(|s| s.psi.ok()) else {
        return Raw::default();
    };
    let mut raw = Raw::graded(p.cpu.some.avg10, CPU_PSI);
    raw.evidence.push(Evidence::Psi {
        some10: p.cpu.some.avg10,
        full10: p.cpu.full.map(|f| f.avg10),
    });
    raw.culprit = culprit(w, Resource::Cpu);
    raw
}
