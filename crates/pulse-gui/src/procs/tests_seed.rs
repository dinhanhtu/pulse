//! FE-012 / DATA-003: the first-table folding is a one-off that a saved layout can veto.

use pulse_core::fold::FoldState;
use pulse_core::procs::UnitPath;

use super::*;
use crate::procs::tests::table;

#[test]
fn the_first_table_folds_the_top_level_units_and_says_so() {
    let mut panel = ProcPanel::default();
    let mut fold = FoldState::default();
    panel.sync(Some(&table()), &mut fold, true);
    assert!(fold.folded_units.contains(&UnitPath::parse("/user.slice")));
    assert!(fold.units_seeded, "the saved layout must be able to tell");
}

// A layout the user saved with every unit unfolded has an empty folded set, as a new file does.
#[test]
fn a_saved_fully_unfolded_tree_is_not_folded_again_on_a_new_start() {
    let mut panel = ProcPanel::default();
    let mut fold = FoldState {
        units_seeded: true,
        ..FoldState::default()
    };
    panel.sync(Some(&table()), &mut fold, true);
    assert!(fold.folded_units.is_empty());
    assert!(panel.rows.iter().all(|r| r.open != Some(false)));
}

#[test]
fn saved_folds_without_the_marker_are_kept_not_added_to() {
    let mut panel = ProcPanel::default();
    let kept = UnitPath::parse("/system.slice");
    let mut fold = FoldState::default();
    fold.folded_units.insert(kept.clone());
    panel.sync(Some(&table()), &mut fold, true);
    assert_eq!(fold.folded_units.len(), 1);
    assert!(fold.folded_units.contains(&kept));
}
