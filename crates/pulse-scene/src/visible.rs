//! Which optional sampler sections a front end needs right now (BL-008): a section is read only
//! while the card that shows it is open.

use pulse_core::VisibleSet;
use pulse_core::fold::{CardId, FoldState};

/// A hidden window (minimised or covered) shows nothing, so it needs nothing optional.
pub fn visible_set(fold: &FoldState, hidden: bool) -> VisibleSet {
    if hidden {
        return VisibleSet::default();
    }
    VisibleSet {
        cpu_detail: fold.is_expanded(CardId::Cpu),
        disks_detail: fold.is_expanded(CardId::Disk),
        net_detail: fold.is_expanded(CardId::Network),
        processes: fold.is_expanded(CardId::Processes),
        why_slow: fold.is_expanded(CardId::Why),
    }
}
