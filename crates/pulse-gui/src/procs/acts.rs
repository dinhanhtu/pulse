//! The keyboard row and the selected process (UI-009, UI-010, FR-014): the row menu and the action
//! it chose. The cursor, the selection and the subject are `pulse-scene`'s, shared with the
//! terminal.

use eframe::egui::{Button, Response};
use pulse_core::actions::{ActionKind, Reason};
use pulse_core::fold::FoldState;
use pulse_core::procs::ProcTable;
use pulse_scene::keys::Command;
use pulse_scene::procrows::{Folded, Picks, ProcRow, RowCursor};

use crate::dialog::{Dialog, Subject, reason_text};

#[derive(Default)]
pub struct Acts {
    /// `--read-only`: no tracking, no selection, no menu (FR-023).
    read_only: bool,
    picks: Picks,
    /// Over every row, groups included, and live even with `--read-only`: folding is not an action.
    cursor: RowCursor,
    /// A key moved the cursor: the next frame scrolls its row into view.
    reveal: bool,
    act: Option<(ActionKind, Subject)>,
}

impl Acts {
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
        if read_only {
            self.picks.clear();
            self.act = None;
        }
    }

    pub fn live(&self) -> bool {
        !self.read_only
    }

    pub fn track(&mut self, t: &ProcTable) {
        if !self.read_only {
            self.picks.track(t);
        }
    }

    /// The panel closed for good: the keyboard row goes with the list.
    pub fn leave(&mut self) {
        self.cursor.clear();
    }

    pub fn cursor_index(&self) -> Option<usize> {
        self.cursor.index()
    }

    /// After a rebuild: the keyboard row follows its row, or keeps its line when that is gone, and
    /// what it lands on is the pick, as in the terminal. Call after `track`.
    pub fn refind(&mut self, rows: &[ProcRow]) {
        self.cursor.refind(rows);
        if let Some(row) = self.cursor.row(rows) {
            land(&mut self.picks, row);
        }
    }

    /// True once per key that moved the cursor.
    pub fn take_reveal(&mut self) -> bool {
        std::mem::take(&mut self.reveal)
    }

    /// The selected process, if its row is in the current list (a filter may hide it).
    pub fn selected_subject(&self, rows: &[ProcRow]) -> Option<Subject> {
        self.picks.selected_subject(rows)
    }

    /// Moves the cursor one row (the arrow keys); false at that end. A process row is picked
    /// with it, a group row picks nothing.
    pub fn step(&mut self, rows: &[ProcRow], dir: isize) -> bool {
        let moved = self.cursor.step(rows, dir);
        if let (true, Some(row)) = (moved, self.cursor.row(rows)) {
            land(&mut self.picks, row);
        }
        self.reveal |= moved;
        moved
    }

    /// Enter, Space and the arrows on the row under the cursor; see `RowCursor::fold_key`.
    pub fn fold_key(&self, rows: &[ProcRow], fold: &mut FoldState, cmd: Command) -> Folded {
        self.cursor.fold_key(rows, fold, cmd)
    }

    /// A click on row `at` puts the keys there.
    pub fn place(&mut self, at: usize, r: &ProcRow) {
        self.cursor.place(at, r);
        land(&mut self.picks, r);
    }

    pub fn take_act(&mut self) -> Option<(ActionKind, Subject)> {
        self.act.take()
    }

    /// A click or right-click selects the row; right-click also opens the menu. Disabled entries
    /// stay visible, and the reasons are written under them.
    pub fn interact(&mut self, dialog: &mut Dialog, resp: &Response, (at, r): (usize, &ProcRow)) {
        let Some(s) = self.picks.subject(r) else {
            return;
        };
        if resp.clicked() || resp.secondary_clicked() {
            self.place(at, r);
        }
        let mut chosen = None;
        resp.context_menu(|ui| {
            let mut why: Vec<Reason> = Vec::new();
            for e in dialog.menu(&s) {
                match e.refusal {
                    None => {
                        if ui.button(e.label).clicked() {
                            chosen = Some(e.kind);
                        }
                    }
                    Some(r) => {
                        ui.add_enabled(false, Button::new(e.label));
                        if !why.contains(&r) {
                            why.push(r);
                        }
                    }
                }
            }
            for r in why {
                ui.weak(reason_text(r));
            }
        });
        if let Some(kind) = chosen {
            self.act = Some((kind, s));
        }
    }
}

/// The cursor lands on `r`: a process is picked, anything else leaves nothing picked. With
/// `--read-only` nothing is tracked, so nothing can be picked.
fn land(picks: &mut Picks, r: &ProcRow) {
    if picks.select_row(r).is_none() {
        picks.deselect();
    }
}

/// What the rows need to be interactive: absent with `--read-only`.
pub struct Live<'a> {
    pub acts: &'a mut Acts,
    pub dialog: &'a mut Dialog,
}
