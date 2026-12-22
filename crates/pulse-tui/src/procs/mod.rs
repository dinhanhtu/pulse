//! The process panel's list (FR-018, FR-019, UI-005): the rows and the cursor. The rows come
//! from `pulse-scene` and so does the subject an action targets, so the window and the terminal
//! list and select the same processes.

use std::cell::Cell;
use std::ops::Range;

use pulse_core::fold::FoldState;
use pulse_core::procs::users::UserNames;
use pulse_core::procs::{ProcTable, UnitNode};
use pulse_scene::act::Subject;
use pulse_scene::keys::Command;
use pulse_scene::procrows::{Folded, Picks, ProcRow, RowCursor, proc_rows, seed_units};

pub mod paint;

#[derive(Default)]
pub struct ProcPanel {
    rows: Vec<ProcRow>,
    users: Option<UserNames>,
    picks: Picks,
    /// Where the keys are; shared with the window.
    cursor: RowCursor,
    /// First row shown last time; interior because drawing only has `&self`.
    scroll: Cell<usize>,
    dirty: bool,
    loaded: bool,
    totals: (usize, usize),
}

fn units(n: &UnitNode) -> usize {
    n.children.iter().map(|c| 1 + units(c)).sum()
}

impl ProcPanel {
    pub fn rows(&self) -> &[ProcRow] {
        &self.rows
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    /// (processes, units) of the last scan, for the header.
    pub fn totals(&self) -> (usize, usize) {
        self.totals
    }

    /// The fold, sort, mode or filter changed: rows are rebuilt on the next `sync`.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Rebuilds the rows after a new scan or a changed view. `table` is `None` while the panel is
    /// closed: the scan only runs while it is shown (BL-008).
    pub fn sync(&mut self, table: Option<&ProcTable>, fold: &mut FoldState, new_scan: bool) {
        let Some(t) = table else {
            // Closed for good: the next opening must not flash the old list.
            *self = Self {
                users: self.users.take(),
                ..Self::default()
            };
            return;
        };
        seed_units(fold, t);
        if !(new_scan || self.dirty || !self.loaded) {
            return;
        }
        let users = self.users.get_or_insert_with(UserNames::load);
        self.rows = proc_rows(t, fold, users);
        self.picks.track(t);
        self.totals = (t.entries.len(), units(&t.tree));
        (self.loaded, self.dirty) = (true, false);
        self.cursor.refind(&self.rows);
    }

    pub fn cursor_index(&self) -> usize {
        self.cursor.index().unwrap_or(0)
    }

    pub fn cursor_row(&self) -> Option<&ProcRow> {
        self.cursor.row(&self.rows)
    }

    /// Moves the cursor; false when it is already at that end, so the caller can hand the focus
    /// to the neighbouring card instead.
    pub fn step(&mut self, dir: isize) -> bool {
        self.cursor.step(&self.rows, dir)
    }

    /// The process under the cursor, for the keys that act on it.
    pub fn subject(&self) -> Option<Subject> {
        self.picks.subject(self.cursor_row()?)
    }

    /// Enter, Space and the arrows on the row under the cursor (`cmd`): a group opens or folds,
    /// and the rows are rebuilt on the next `sync`.
    pub fn fold_key(&mut self, fold: &mut FoldState, cmd: Command) -> Folded {
        let done = self.cursor.fold_key(&self.rows, fold, cmd);
        self.dirty |= done == Folded::Group;
        done
    }

    /// The rows to draw in `height` lines: the same window while the cursor is inside it.
    pub fn window(&self, height: usize) -> Range<usize> {
        let n = self.rows.len();
        let h = height.min(n);
        let mut start = self.scroll.get().min(n - h);
        if let Some(c) = self.cursor.index() {
            if c < start {
                start = c;
            } else if c >= start + h {
                start = c + 1 - h;
            }
        }
        self.scroll.set(start);
        start..start + h
    }
}

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod tests_paint;
