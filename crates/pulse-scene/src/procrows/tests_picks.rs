//! The selection and the unit seeding are shared, so a key in the window and in the terminal
//! lands on the same process and the first scan folds the same groups (UI-007, UI-009).

use super::picks::{Picks, seed_units};
use super::tests::{p, table, users};
use super::*;

fn rows() -> Vec<ProcRow> {
    proc_rows(&table(), &FoldState::default(), &users())
}

fn process<'a>(rows: &'a [ProcRow], name: &str) -> &'a ProcRow {
    rows.iter().find(|r| r.label == name).expect("row")
}

#[test]
fn a_selected_row_becomes_a_subject_with_the_identity_of_the_last_scan() {
    let (rows, mut picks) = (rows(), Picks::default());
    picks.track(&table());
    let s = picks
        .select_row(process(&rows, "nginx"))
        .expect("a process row");
    assert_eq!(
        (s.pid, s.start_ticks, s.uid, s.name.as_str()),
        (2, 1, 1000, "nginx")
    );
    assert!(picks.is_selected(process(&rows, "nginx")));
    assert!(!picks.is_selected(process(&rows, "sshd")));
    assert_eq!(picks.selected_subject(&rows), Some(s));
}

#[test]
fn a_group_row_has_no_subject() {
    let (rows, mut picks) = (rows(), Picks::default());
    picks.track(&table());
    assert_eq!(picks.select_row(process(&rows, "system.slice")), None);
}

#[test]
fn a_selection_whose_process_is_gone_or_reused_is_dropped() {
    let (rows, mut picks) = (rows(), Picks::default());
    picks.track(&table());
    picks.select_row(process(&rows, "nginx"));
    let mut reused = table();
    reused.entries[1] = p(2, "/system.slice/nginx.service", "other", 0.0, 1);
    reused.entries[1].start_ticks = 99;
    picks.track(&reused);
    assert_eq!(picks.selected_subject(&rows), None);
}

#[test]
fn a_selection_a_filter_hides_has_no_subject_until_it_is_back() {
    let (rows, mut picks) = (rows(), Picks::default());
    picks.track(&table());
    picks.select_row(process(&rows, "nginx"));
    let visible: Vec<ProcRow> = rows
        .iter()
        .filter(|r| r.label != "nginx")
        .cloned()
        .collect();
    assert_eq!(picks.selected_subject(&visible), None);
    assert!(picks.selected_subject(&rows).is_some());
}

#[test]
fn seeding_folds_the_top_level_units_once_and_never_again() {
    let mut f = FoldState::default();
    seed_units(&mut f, &table());
    assert!(f.units_seeded && f.folded_units.len() == 2);
    f.folded_units.clear();
    seed_units(&mut f, &table());
    assert!(
        f.folded_units.is_empty(),
        "a fully unfolded tree stays unfolded"
    );
}

#[test]
fn a_tree_unfolded_before_the_marker_existed_is_left_alone() {
    let mut f = FoldState::default();
    f.folded_units.insert(UnitPath::parse("/user.slice"));
    seed_units(&mut f, &table());
    assert_eq!(f.folded_units.len(), 1);
}
