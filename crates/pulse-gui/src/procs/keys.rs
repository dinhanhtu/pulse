//! The keyboard on the panel's rows (FR-014): what the cursor is on, and how the keys move and
//! fold it. The rules are `pulse-scene`'s, so the terminal front end answers the same keys.

use pulse_core::fold::FoldState;
use pulse_scene::keys::Command;
use pulse_scene::procrows::{Folded, ProcRow};

use super::ProcPanel;
use crate::dialog::Subject;

impl ProcPanel {
    pub fn rows(&self) -> &[ProcRow] {
        &self.rows
    }

    /// The row the keyboard is on, groups included.
    pub fn cursor_row(&self) -> Option<&ProcRow> {
        self.rows.get(self.acts.cursor_index()?)
    }

    /// The selected process, for the keys that act on it.
    pub fn selected_subject(&self) -> Option<Subject> {
        self.acts.selected_subject(&self.rows)
    }

    /// Up and Down move the keyboard row, groups included; false at the end of the list.
    pub fn step_row(&mut self, dir: isize) -> bool {
        self.acts.step(&self.rows, dir)
    }

    /// Enter, Space and the arrows on the row under the keyboard: a group opens or folds, and the
    /// rows are rebuilt on the next `sync`.
    pub fn fold_key(&mut self, fold: &mut FoldState, cmd: Command) -> Folded {
        let done = self.acts.fold_key(&self.rows, fold, cmd);
        self.dirty |= done == Folded::Group;
        done
    }
}
