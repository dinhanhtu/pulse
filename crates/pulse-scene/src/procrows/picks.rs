use std::collections::HashMap;

use pulse_core::fold::FoldState;
use pulse_core::procs::ProcTable;

use super::{ProcRow, RowKind};
use crate::act::Subject;

/// Top-level units start folded, once: the marker lives in the saved layout, so a tree the user
/// unfolded completely (an empty set) is not folded again on the next start (UI-007).
pub fn seed_units(fold: &mut FoldState, t: &ProcTable) {
    if fold.units_seeded {
        return;
    }
    fold.units_seeded = true;
    if fold.folded_units.is_empty() {
        fold.folded_units
            .extend(t.tree.children.iter().map(|c| c.path.clone()));
    }
}

/// The selected process and who every pid belongs to, for the keys and menus that act on it.
#[derive(Default)]
pub struct Picks {
    /// pid -> (start_ticks, uid) of the last scan: the parts of a `Subject` a row does not carry.
    idents: HashMap<u32, (u64, u32)>,
    /// The identity, not just the pid, so a reused pid is not still selected.
    selected: Option<(u32, u64)>,
}

impl Picks {
    /// Remembers who the pids belong to and drops a selection whose process is gone.
    pub fn track(&mut self, t: &ProcTable) {
        self.idents.clear();
        let all = t.entries.iter().map(|e| (e.pid, (e.start_ticks, e.uid)));
        self.idents.extend(all);
        let alive = |(pid, start): (u32, u64)| self.idents.get(&pid).is_some_and(|i| i.0 == start);
        if !self.selected.is_some_and(alive) {
            self.selected = None;
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The keyboard moved onto a row that is not a process: no process stays selected.
    pub fn deselect(&mut self) {
        self.selected = None;
    }

    pub fn is_selected(&self, r: &ProcRow) -> bool {
        r.kind == RowKind::Process && self.selected.is_some_and(|(pid, _)| Some(pid) == r.pid)
    }

    pub fn subject(&self, r: &ProcRow) -> Option<Subject> {
        let pid = r.pid?;
        let &(start_ticks, uid) = self.idents.get(&pid)?;
        Some(Subject {
            pid,
            start_ticks,
            uid,
            nice: r.nice,
            name: r.label.clone(),
        })
    }

    /// Selects a process row; a group row selects nothing.
    pub fn select_row(&mut self, r: &ProcRow) -> Option<Subject> {
        let s = self.subject(r)?;
        self.selected = Some((s.pid, s.start_ticks));
        Some(s)
    }

    /// The selected process, if its row is in the current list (a filter may hide it).
    pub fn selected_subject(&self, rows: &[ProcRow]) -> Option<Subject> {
        let row = rows.iter().find(|r| self.is_selected(r))?;
        self.subject(row)
    }
}
