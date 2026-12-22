//! The keyboard row of the process panel, and what Enter, Space and the arrows do with it. Both
//! front ends hold one, so a group row folds from the keyboard the same way in the window and in
//! the terminal (FR-014, FR-032).

use pulse_core::fold::FoldState;
use pulse_core::procs::UnitPath;

use super::{ProcRow, RowKind};
use crate::keys::{Command, want};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Ident {
    Group(UnitPath),
    Process(u32),
}

fn ident(r: &ProcRow) -> Ident {
    match r.pid {
        Some(pid) if r.kind == RowKind::Process => Ident::Process(pid),
        _ => Ident::Group(r.unit.clone()),
    }
}

/// What a fold key did while the process panel had the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folded {
    /// A group opened or folded: the rows must be rebuilt.
    Group,
    /// Nothing changed and nothing else may: the key was for a row.
    Held,
    /// The key is for the focused card: the caller folds that.
    Card,
}

#[derive(Debug, Default)]
pub struct RowCursor {
    /// Row index; None until a key or a click puts it somewhere, so opening the panel selects
    /// nothing.
    at: Option<usize>,
    /// What the cursor sits on, to find it again after the list is rebuilt.
    on: Option<Ident>,
}

impl RowCursor {
    pub fn index(&self) -> Option<usize> {
        self.at
    }

    pub fn row<'a>(&self, rows: &'a [ProcRow]) -> Option<&'a ProcRow> {
        rows.get(self.at?)
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// A click put the cursor on row `at`, so the keys go on from there.
    pub fn place(&mut self, at: usize, row: &ProcRow) {
        (self.at, self.on) = (Some(at), Some(ident(row)));
    }

    /// Puts the cursor back on its row after the list was rebuilt, or on the line it was on
    /// when that row is gone.
    pub fn refind(&mut self, rows: &[ProcRow]) {
        let Some(at) = self.at else { return };
        let found = self
            .on
            .as_ref()
            .and_then(|id| rows.iter().position(|r| &ident(r) == id));
        let last = rows.len().checked_sub(1);
        self.at = found.or(last.map(|l| at.min(l)));
        self.on = self.row(rows).map(ident);
    }

    /// Moves the cursor over every row, groups included; false when it is already at that end,
    /// so the caller can hand the focus to the neighbouring card instead.
    pub fn step(&mut self, rows: &[ProcRow], dir: isize) -> bool {
        let Some(last) = rows.len().checked_sub(1) else {
            return false;
        };
        let next = match (self.at, dir > 0) {
            (None, true) => 0,
            (None, false) => last,
            (Some(c), true) if c < last => c + 1,
            (Some(c), false) if c > 0 => c - 1,
            _ => return false,
        };
        (self.at, self.on) = (Some(next), Some(ident(&rows[next])));
        true
    }

    /// Enter, Space, Right and Left (`cmd`) on the group under the cursor open or fold it. On any
    /// other row Enter and Space are held, so they do not close the whole panel; the arrows go to
    /// the card, which is how Left leaves a process. A search forces the groups open: its keys
    /// leave the folds alone, as its clicks do.
    pub fn fold_key(&self, rows: &[ProcRow], fold: &mut FoldState, cmd: Command) -> Folded {
        let Some(r) = self.row(rows) else {
            return Folded::Card;
        };
        let want = want(cmd);
        let open = r.open.filter(|_| r.kind == RowKind::Group);
        match open {
            Some(_) if !fold.filter.is_empty() => Folded::Held,
            Some(open) if want != Some(open) => {
                fold.toggle_unit(&r.unit);
                Folded::Group
            }
            _ if cmd == Command::Toggle => Folded::Held,
            _ => Folded::Card,
        }
    }
}
