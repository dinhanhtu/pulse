//! FR-010: memory pressure, merged with swap, direct reclaim and major faults.

use super::table::{CLEAR_SHARE, MAJOR_FAULTS_PER_S, MEM_FULL_CRIT, MEM_PSI, SWAP_PAGES_PER_S};
use super::{Raw, Window, culprit};
use crate::diag::finding::{Evidence, Severity};
use crate::diag::types::Resource;

pub fn rule(w: &Window) -> Raw {
    let Some(p) = w.cur().and_then(|s| s.psi.ok()) else {
        return Raw::default();
    };
    let some = p.memory.some.avg10;
    let full = p.memory.full.map(|f| f.avg10);
    let mut raw = Raw::graded(some, MEM_PSI);
    if full.is_some_and(|f| f >= MEM_FULL_CRIT) {
        raw.level = Some(Severity::Critical);
    }
    raw.below_clear &= full.is_none_or(|f| f < MEM_FULL_CRIT * CLEAR_SHARE);
    raw.evidence.push(Evidence::Psi {
        some10: some,
        full10: full,
    });

    // Counters need two reads; without them the pressure alone decides.
    let swap = w
        .rate(|s| s.vm.ok().map(|v| v.pswpin))
        .zip(w.rate(|s| s.vm.ok().map(|v| v.pswpout)));
    let direct = w.rate(|s| s.vm.ok().map(|v| v.pgscan_direct));
    let stalls = w.rate(|s| s.vm.ok().map(|v| v.allocstall));
    let major = w.rate(|s| s.vm.ok().map(|v| v.pgmajfault));
    let swap_pps = swap.map(|(i, o)| i + o).unwrap_or(0.0);
    let major_pps = major.unwrap_or(0.0);
    if swap_pps >= SWAP_PAGES_PER_S || major_pps >= MAJOR_FAULTS_PER_S {
        raw.level = raw.level.max(Some(Severity::Warning));
    }
    raw.below_clear &=
        swap_pps < SWAP_PAGES_PER_S * CLEAR_SHARE && major_pps < MAJOR_FAULTS_PER_S * CLEAR_SHARE;
    if let Some((i, o)) = swap.filter(|_| swap_pps >= SWAP_PAGES_PER_S) {
        raw.evidence.push(Evidence::Swap {
            in_pps: i,
            out_pps: o,
        });
    }
    if direct.unwrap_or(0.0) > 0.0 || stalls.unwrap_or(0.0) > 0.0 {
        raw.evidence.push(Evidence::Reclaim {
            direct_pps: direct.unwrap_or(0.0),
        });
    }
    if major_pps >= MAJOR_FAULTS_PER_S {
        raw.evidence.push(Evidence::Faults { major_pps });
    }
    raw.culprit = culprit(w, Resource::Memory);
    let unit_swap = w.cur().and_then(|s| s.culprits.ok()).and_then(|v| {
        v.iter()
            .find(|p| p.resource == Resource::Memory)
            .and_then(|p| p.unit_swap_bytes)
    });
    if let Some(bytes) = unit_swap.filter(|b| *b > 0) {
        raw.evidence.push(Evidence::UnitSwap { bytes });
    }
    raw
}
