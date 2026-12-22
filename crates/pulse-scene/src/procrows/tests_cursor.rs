//! FR-014 / FR-032: the keyboard row and the fold keys are shared, so a group folds from the
//! keyboard the same way in the window and in the terminal.

use super::cursor::{Folded, RowCursor};
use super::tests::{table, users};
use super::*;
use crate::keys::Command;

fn rows(fold: &FoldState) -> Vec<ProcRow> {
    proc_rows(&table(), fold, &users())
}

/// A cursor on the first row that satisfies `pick`.
fn on(rows: &[ProcRow], pick: impl Fn(&ProcRow) -> bool) -> RowCursor {
    let at = rows.iter().position(pick).expect("a row");
    let mut c = RowCursor::default();
    c.place(at, &rows[at]);
    c
}

fn group(r: &ProcRow) -> bool {
    r.kind == RowKind::Group
}

#[test]
fn stepping_walks_every_row_groups_included_and_stops_at_the_ends() {
    let rows = rows(&FoldState::default());
    let mut c = RowCursor::default();
    assert!(c.row(&rows).is_none(), "opening the panel selects nothing");
    for (i, r) in rows.iter().enumerate() {
        assert!(c.step(&rows, 1), "row {i}");
        assert_eq!(c.row(&rows), Some(r));
    }
    assert!(
        !c.step(&rows, 1),
        "past the last row the caller moves the focus"
    );
    assert_eq!(c.index(), Some(rows.len() - 1));
    assert!(c.step(&rows, -1));
    assert_eq!(c.index(), Some(rows.len() - 2));
}

#[test]
fn stepping_up_from_nothing_starts_at_the_last_row_and_an_empty_list_has_none() {
    let rows = rows(&FoldState::default());
    let mut c = RowCursor::default();
    assert!(c.step(&rows, -1));
    assert_eq!(c.index(), Some(rows.len() - 1));
    assert!(!RowCursor::default().step(&[], 1));
}

#[test]
fn a_group_folds_and_opens_under_the_fold_keys() {
    let mut fold = FoldState::default();
    let before = rows(&fold);
    let c = on(&before, group);
    assert_eq!(
        c.fold_key(&before, &mut fold, Command::Expand),
        Folded::Card,
        "already open"
    );
    assert!(fold.folded_units.is_empty());
    assert_eq!(
        c.fold_key(&before, &mut fold, Command::Collapse),
        Folded::Group
    );
    assert_eq!(fold.folded_units.len(), 1);
    let folded = rows(&fold);
    assert!(folded.len() < before.len());
    assert_eq!(
        c.fold_key(&folded, &mut fold, Command::Collapse),
        Folded::Card,
        "already folded"
    );
    assert_eq!(
        c.fold_key(&folded, &mut fold, Command::Toggle),
        Folded::Group
    );
    assert!(fold.folded_units.is_empty());
    assert_eq!(
        c.fold_key(&folded, &mut fold, Command::Expand),
        Folded::Group
    );
}

#[test]
fn on_a_process_enter_is_held_and_the_arrows_go_to_the_card() {
    let mut fold = FoldState::default();
    let rows = rows(&fold);
    let c = on(&rows, |r| !group(r));
    assert_eq!(c.fold_key(&rows, &mut fold, Command::Toggle), Folded::Held);
    assert_eq!(
        c.fold_key(&rows, &mut fold, Command::Collapse),
        Folded::Card
    );
    assert_eq!(c.fold_key(&rows, &mut fold, Command::Expand), Folded::Card);
    assert!(fold.folded_units.is_empty());
    let nowhere = RowCursor::default();
    assert_eq!(
        nowhere.fold_key(&rows, &mut fold, Command::Toggle),
        Folded::Card
    );
}

#[test]
fn a_search_forces_groups_open_and_its_keys_leave_the_folds_alone() {
    let mut fold = FoldState {
        filter: "nginx".into(),
        ..FoldState::default()
    };
    let rows = rows(&fold);
    let c = on(&rows, group);
    for cmd in [Command::Toggle, Command::Collapse, Command::Expand] {
        assert_eq!(c.fold_key(&rows, &mut fold, cmd), Folded::Held, "{cmd:?}");
    }
    assert!(fold.folded_units.is_empty());
}

#[test]
fn the_cursor_follows_its_row_when_the_list_is_rebuilt() {
    let mut fold = FoldState::default();
    let before = rows(&fold);
    let mut c = on(&before, |r| r.label == "firefox");
    let at = c.index().expect("placed");
    fold.folded_units.insert(UnitPath::parse("/system.slice"));
    let after = rows(&fold);
    c.refind(&after);
    assert!(c.index() < Some(at), "the rows above it folded away");
    assert_eq!(c.row(&after).map(|r| r.label.as_str()), Some("firefox"));
}

#[test]
fn a_cursor_whose_row_is_gone_stays_on_its_line_or_the_last_one() {
    let fold = FoldState::default();
    let before = rows(&fold);
    let mut c = on(&before, |r| r.label == "firefox");
    c.refind(&before[..2]);
    assert_eq!(c.index(), Some(1));
}
