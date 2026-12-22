//! Fold and view state shared by both front ends; only these methods mutate it (TC-011).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::procs::UnitPath;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardId {
    Cpu,
    Memory,
    Disk,
    Network,
    Temperature,
    Battery,
    Gpu,
    Why,
    Processes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortKey {
    Cpu,
    Mem,
    Pid,
    Name,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProcMode {
    Grouped,
    Flat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldState {
    pub expanded_cards: BTreeSet<CardId>,
    pub folded_units: BTreeSet<UnitPath>,
    pub proc_mode: ProcMode,
    pub sort: SortKey,
    pub sort_desc: bool,
    /// Never persisted (DATA-003).
    pub filter: String,
    pub theme: ThemeChoice,
    pub reduce_motion: bool,
    /// The process panel has folded its top-level units once. Saved with the layout: an empty
    /// `folded_units` alone cannot tell "never seeded" from "the user unfolded everything".
    pub units_seeded: bool,
}

impl Default for FoldState {
    fn default() -> Self {
        Self {
            expanded_cards: BTreeSet::new(),
            folded_units: BTreeSet::new(),
            proc_mode: ProcMode::Grouped,
            sort: SortKey::Cpu,
            sort_desc: true,
            filter: String::new(),
            theme: ThemeChoice::Dark,
            reduce_motion: false,
            units_seeded: false,
        }
    }
}

impl FoldState {
    pub fn is_expanded(&self, id: CardId) -> bool {
        self.expanded_cards.contains(&id)
    }

    pub fn toggle_card(&mut self, id: CardId) {
        if !self.expanded_cards.remove(&id) {
            self.expanded_cards.insert(id);
        }
    }

    pub fn toggle_unit(&mut self, path: &UnitPath) {
        if !self.folded_units.remove(path) {
            self.folded_units.insert(path.clone());
        }
    }

    /// Choosing the active key flips the direction; a new key starts descending for the numeric
    /// keys and ascending for the text keys.
    pub fn set_sort(&mut self, key: SortKey) {
        if self.sort == key {
            self.sort_desc = !self.sort_desc;
        } else {
            self.sort = key;
            self.sort_desc = matches!(key, SortKey::Cpu | SortKey::Mem);
        }
    }

    pub fn set_filter(&mut self, s: &str) {
        self.filter = s.to_owned();
    }

    pub fn toggle_theme(&mut self) {
        self.theme = match self.theme {
            ThemeChoice::Dark => ThemeChoice::Light,
            ThemeChoice::Light => ThemeChoice::Dark,
        };
    }

    /// A group is drawn open while a filter is active and something inside matches, whatever
    /// the user folded; clearing the filter restores the folds because they were never changed.
    pub fn unit_open(&self, path: &UnitPath, has_match: bool) -> bool {
        if self.filter.is_empty() {
            !self.folded_units.contains(path)
        } else {
            has_match
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_folded_grouped_cpu_desc_dark() {
        let s = FoldState::default();
        assert!(s.expanded_cards.is_empty() && s.folded_units.is_empty());
        assert_eq!(
            (s.proc_mode, s.sort, s.sort_desc, s.theme),
            (ProcMode::Grouped, SortKey::Cpu, true, ThemeChoice::Dark)
        );
        assert!(s.filter.is_empty() && !s.reduce_motion);
    }

    #[test]
    fn operations_toggle_and_are_their_own_inverse() {
        let mut s = FoldState::default();
        let u = UnitPath::parse("/system.slice/a.service");
        s.toggle_card(CardId::Network);
        s.toggle_unit(&u);
        s.toggle_theme();
        assert!(
            s.is_expanded(CardId::Network)
                && s.folded_units.contains(&u)
                && s.theme == ThemeChoice::Light
        );
        s.toggle_card(CardId::Network);
        s.toggle_unit(&u);
        s.toggle_theme();
        assert_eq!(s, FoldState::default());
    }

    #[test]
    fn sort_key_change_and_repeat() {
        let mut s = FoldState::default();
        s.set_sort(SortKey::Cpu);
        assert!(!s.sort_desc, "same key flips");
        s.set_sort(SortKey::Mem);
        assert_eq!((s.sort, s.sort_desc), (SortKey::Mem, true));
        s.set_sort(SortKey::Name);
        assert_eq!((s.sort, s.sort_desc), (SortKey::Name, false));
    }

    #[test]
    fn filter_opens_matching_groups_only_while_non_empty() {
        let mut s = FoldState::default();
        let u = UnitPath::parse("/a");
        s.toggle_unit(&u);
        assert!(!s.unit_open(&u, true));
        s.set_filter("x");
        assert!(s.unit_open(&u, true) && !s.unit_open(&u, false));
        s.set_filter("");
        assert!(!s.unit_open(&u, true), "folds restored");
    }
}
