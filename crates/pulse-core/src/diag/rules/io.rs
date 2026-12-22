//! FR-012: IO pressure, with the slowest device's wait and queue beside the pressure.

use super::disk::slowest;
use super::table::IO_PSI;
use super::{Raw, Window, culprit};
use crate::diag::finding::Evidence;
use crate::diag::types::Resource;

pub fn rule(w: &Window) -> Raw {
    let Some(p) = w.cur().and_then(|s| s.psi.ok()) else {
        return Raw::default();
    };
    let mut raw = Raw::graded(p.io.some.avg10, IO_PSI);
    raw.evidence.push(Evidence::Psi {
        some10: p.io.some.avg10,
        full10: p.io.full.map(|f| f.avg10),
    });
    raw.evidence.extend(slowest(w));
    raw.culprit = culprit(w, Resource::Io);
    raw
}
