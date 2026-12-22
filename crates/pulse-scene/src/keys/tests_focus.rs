//! Focus stepping and fold toggling are shared, so the window and the terminal cannot differ.

use super::*;
use pulse_core::fold::CardId::*;

#[test]
fn focus_wraps_and_starts_at_the_end_it_moves_towards() {
    let ids = [Cpu, Memory, Disk];
    assert_eq!(step_focus(&ids, None, 1), Some(Cpu));
    assert_eq!(step_focus(&ids, None, -1), Some(Disk));
    assert_eq!(step_focus(&ids, Some(Disk), 1), Some(Cpu));
    assert_eq!(step_focus(&ids, Some(Cpu), -1), Some(Disk));
    assert_eq!(step_focus(&ids, Some(Network), 1), Some(Cpu));
    assert_eq!(step_focus(&[], None, 1), None);
}

#[test]
fn set_expanded_toggles_or_only_acts_when_the_state_differs() {
    let mut f = FoldState::default();
    assert!(!set_expanded(&mut f, None, None), "nothing focused");
    assert!(set_expanded(&mut f, Some(Cpu), None));
    assert!(f.is_expanded(Cpu));
    assert!(!set_expanded(&mut f, Some(Cpu), Some(true)), "already open");
    assert!(set_expanded(&mut f, Some(Cpu), Some(false)));
    assert!(!f.is_expanded(Cpu));
    assert!(!set_expanded(&mut f, Some(Cpu), Some(false)));
}

#[test]
fn only_open_cards_ask_for_their_optional_section() {
    use crate::visible::visible_set;
    let mut f = FoldState::default();
    assert_eq!(visible_set(&f, false), pulse_core::VisibleSet::default());
    f.toggle_card(Disk);
    f.toggle_card(Processes);
    let v = visible_set(&f, false);
    assert!(v.disks_detail && v.processes && !v.cpu_detail && !v.net_detail);
    assert_eq!(visible_set(&f, true), pulse_core::VisibleSet::default());
}
