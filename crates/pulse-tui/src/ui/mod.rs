//! What a key does in the terminal (FR-032): the shared key map turned into fold changes,
//! focus, search and process actions, in the same way `pulse-gui` does it. The only addition is
//! the row cursor of the process panel, because there is no mouse to pick a row with.

use std::time::Instant;

use pulse_core::actions::ActionKind;
use pulse_core::fold::{CardId, FoldState};
use pulse_scene::act::nicer;
use pulse_scene::keys::{Command, Key, KeyMode, apply_view, map, set_expanded, step_focus, want};
use pulse_scene::procrows::Folded;

use crate::dialog::Dialog;
use crate::procs::ProcPanel;

pub struct Ui {
    pub fold: FoldState,
    pub focus: Option<CardId>,
    pub mode: KeyMode,
    pub procs: ProcPanel,
    pub dialog: Dialog,
}

impl Ui {
    pub fn new(fold: FoldState, read_only: bool) -> Self {
        Self {
            fold,
            focus: None,
            mode: KeyMode::Normal,
            procs: ProcPanel::default(),
            dialog: Dialog::new(read_only),
        }
    }

    pub fn panel_open(&self) -> bool {
        self.fold.is_expanded(CardId::Processes)
    }

    /// The process panel is open and has the focus: the arrow keys then pick rows.
    pub fn in_panel(&self) -> bool {
        self.focus == Some(CardId::Processes) && self.panel_open()
    }

    /// `ids` are the focusable cards in order, the process panel last. True to quit.
    pub fn key(&mut self, key: Key, ids: &[CardId], now: Instant) -> bool {
        // Ctrl-C leaves from anywhere, a confirmation and the search box included.
        if key == Key::Ctrl('c') {
            return true;
        }
        // A confirmation owns every key: nothing behind it may act (FR-021).
        if self.dialog.key(key, now) {
            return false;
        }
        let Some(cmd) = map(key, self.mode) else {
            return false;
        };
        let quit = match self.mode {
            KeyMode::Filter => {
                self.search(cmd, key);
                false
            }
            KeyMode::Normal => self.command(cmd, key, ids, now),
        };
        if !self.panel_open() {
            // Closed for good: the scan stops, and the next opening starts from the top.
            self.mode = KeyMode::Normal;
            self.procs.sync(None, &mut self.fold, false);
        }
        quit
    }

    /// The search box has the keyboard: letters are text; up and down still pick rows.
    fn search(&mut self, cmd: Command, key: Key) {
        match (cmd, key) {
            (Command::FocusNext, Key::Down) => _ = self.procs.step(1),
            (Command::FocusPrev, Key::Up) => _ = self.procs.step(-1),
            _ => {
                if apply_view(cmd, &mut self.fold, &mut self.mode) {
                    self.procs.mark_dirty();
                }
            }
        }
    }

    fn command(&mut self, cmd: Command, key: Key, ids: &[CardId], now: Instant) -> bool {
        match cmd {
            Command::FocusNext | Command::FocusPrev => {
                let dir = if cmd == Command::FocusNext { 1 } else { -1 };
                let rows = matches!(key, Key::Up | Key::Down | Key::Char('j' | 'k'));
                // At the end of the list the focus moves on to the next card.
                if !(rows && self.in_panel() && self.procs.step(dir)) {
                    self.focus = step_focus(ids, self.focus, dir);
                }
            }
            Command::Toggle | Command::Expand | Command::Collapse => self.fold_key(cmd),
            Command::StartFilter => {
                set_expanded(&mut self.fold, Some(CardId::Processes), Some(true));
                self.focus = Some(CardId::Processes);
                self.mode = KeyMode::Filter;
            }
            Command::ToggleTheme => _ = apply_view(cmd, &mut self.fold, &mut self.mode),
            Command::SortBy(_) | Command::ToggleMode if self.panel_open() => {
                apply_view(cmd, &mut self.fold, &mut self.mode);
                self.procs.mark_dirty();
            }
            Command::Signal(_) | Command::Renice => self.act(cmd, now),
            Command::Cancel if !self.fold.filter.is_empty() => {
                self.fold.filter.clear();
                self.procs.mark_dirty();
            }
            Command::Quit => return true,
            _ => {}
        }
        false
    }

    /// Enter, Space and the arrows fold the group under the row cursor first, and the focused
    /// card otherwise, so the same keys that fold a card fold a group.
    fn fold_key(&mut self, cmd: Command) {
        if self.in_panel() && self.procs.fold_key(&mut self.fold, cmd) != Folded::Card {
            return;
        }
        set_expanded(&mut self.fold, self.focus, want(cmd));
    }

    /// `x X z Z r` act on the selected process. A refusal is said in the result line, because a
    /// key has no disabled entry to explain it. With `--read-only` there is nothing to do (FR-023).
    fn act(&mut self, cmd: Command, now: Instant) {
        if !self.in_panel() || !self.dialog.enabled() {
            return;
        }
        let Some(s) = self.procs.subject() else {
            self.dialog
                .say("Select a process first (\u{2191}\u{2193})", now);
            return;
        };
        let kind = match cmd {
            Command::Signal(sig) => ActionKind::Signal(sig),
            _ => nicer(s.nice),
        };
        self.dialog.request(kind, &s, now);
    }
}

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod tests_acts;
#[cfg(test)]
mod tests_procs;
