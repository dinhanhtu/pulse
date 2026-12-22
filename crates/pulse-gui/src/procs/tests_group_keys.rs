//! QA-021 / TC-012 / FR-014: a process group folds from the keyboard, with the keys that fold a
//! card and the keys the terminal front end uses: the arrows walk every row, groups included, and
//! Enter, Space, Right and Left open or fold the group under the pick.

use eframe::egui::Key;
use pulse_core::fold::CardId;

use super::tests_rig::Rig;

/// A window whose process panel is open, grouped, and holds the focus.
fn grouped() -> Rig {
    let mut r = Rig::new(true);
    r.text("/");
    r.key(Key::Escape);
    r
}

const TOP: [&str; 2] = ["system.slice", "user.slice"];

#[test]
fn a_group_row_picks_no_process_and_the_arrows_go_on_into_the_members_once_it_is_open() {
    let mut r = grouped();
    r.key(Key::ArrowDown);
    assert_eq!(r.view.procs.selected_subject(), None);
    r.key(Key::Enter);
    for _ in 0..10 {
        if r.view.procs.selected_subject().is_some() {
            break;
        }
        r.key(Key::ArrowDown);
    }
    assert!(r.view.procs.selected_subject().is_some(), "{:?}", r.rows());
}

#[test]
fn enter_unfolds_the_group_under_the_pick_and_enter_again_folds_it() {
    let mut r = grouped();
    r.key(Key::ArrowDown);
    r.key(Key::Enter);
    assert!(r.rows().len() > TOP.len(), "{:?}", r.rows());
    assert_eq!(r.rows()[0], "system.slice");
    assert!(
        r.view.fold.is_expanded(CardId::Processes),
        "the panel stays open"
    );
    r.key(Key::Enter);
    assert_eq!(r.rows(), TOP);
    assert!(r.view.fold.is_expanded(CardId::Processes));
}

#[test]
fn space_right_and_left_fold_a_group_like_they_fold_a_card_and_left_on_a_folded_one_folds_the_panel()
 {
    let mut r = grouped();
    r.key(Key::ArrowDown);
    r.key(Key::Space);
    let open = r.rows().len();
    assert!(open > TOP.len());
    r.key(Key::ArrowRight);
    assert_eq!(
        r.rows().len(),
        open,
        "Right on an open group changes nothing"
    );
    r.key(Key::ArrowLeft);
    assert_eq!(r.rows(), TOP);
    r.key(Key::ArrowRight);
    assert!(r.rows().len() > TOP.len());
    r.key(Key::ArrowLeft);
    // As in the terminal: a group already folded hands Left to the card, which folds the panel.
    r.key(Key::ArrowLeft);
    assert!(!r.view.fold.is_expanded(CardId::Processes));
}

#[test]
fn enter_on_a_process_row_leaves_the_panel_and_the_groups_alone() {
    let mut r = grouped();
    r.key(Key::ArrowDown);
    r.key(Key::Enter);
    let rows = r.rows();
    r.key(Key::ArrowDown);
    r.key(Key::ArrowDown);
    assert!(
        r.view.procs.selected_subject().is_some(),
        "a process is picked: {rows:?}"
    );
    r.key(Key::Enter);
    assert_eq!(r.rows(), rows);
    assert!(r.view.fold.is_expanded(CardId::Processes));
}

#[test]
fn the_pick_stays_on_its_group_when_a_new_scan_rebuilds_the_list() {
    let mut r = grouped();
    r.key(Key::ArrowDown);
    r.key(Key::ArrowDown);
    r.view.sync_procs(Some(&r.table), true);
    r.key(Key::Enter);
    assert!(r.rows().len() > TOP.len());
    assert_eq!(r.rows()[0], "system.slice");
    assert_eq!(
        r.rows().last().map(String::as_str),
        Some("firefox"),
        "user.slice opened, not system.slice"
    );
}

// Rows below the list's window are not laid out, so a cursor that walked off the bottom must be
// scrolled to by arithmetic: the row must be painted a few frames later.
#[test]
fn the_arrows_scroll_a_group_row_far_below_the_first_screen_into_view() {
    let mut r = Rig::new(true);
    r.table = super::tests::table_of(40, 1);
    r.load();
    r.text("/");
    r.key(Key::Escape);
    for _ in 0..31 {
        r.key(Key::ArrowDown);
    }
    for _ in 0..6 {
        r.frame(vec![]);
    }
    let cursor = r.view.procs.cursor_row().expect("a row").clone();
    let index = r.view.procs.rows().iter().position(|x| *x == cursor);
    assert!(
        index > Some(super::layout::MAX_ROWS),
        "past the first screen: {index:?}"
    );
    assert!(
        r.painted(&cursor.label),
        "the row under the cursor is drawn: {cursor:?}"
    );
}

// The ring and the subject must name the same process: when the picked one exits, the ring stays on
// its line (as in the terminal), and what is under it is the pick.
#[test]
fn when_the_picked_process_exits_the_pick_moves_with_the_ring_to_the_row_that_took_its_line() {
    use pulse_core::procs::ProcTable;
    use pulse_core::procs::tree::{Totals, build};

    let mut r = grouped();
    r.key(Key::ArrowDown);
    r.key(Key::Enter);
    r.key(Key::ArrowDown);
    r.key(Key::ArrowDown);
    let gone = r.view.procs.selected_subject().expect("a process").pid;
    let entries: Vec<_> = r
        .table
        .entries
        .iter()
        .filter(|e| e.pid != gone)
        .cloned()
        .collect();
    let tree = build(&entries, &Totals::new());
    r.table = ProcTable {
        entries,
        tree,
        cgroup_v2: true,
    };
    r.view.sync_procs(Some(&r.table), true);
    let ring = r.view.procs.cursor_row().expect("the ring stays").clone();
    let pick = r.view.procs.selected_subject().map(|s| s.pid);
    assert!(ring.pid.is_some(), "the ring is on a process: {ring:?}");
    assert_eq!(pick, ring.pid, "the subject is the row under the ring");
    assert_ne!(pick, Some(gone));
}
