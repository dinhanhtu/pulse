//! Keyboard: the shared key map turned into fold changes, search focus and process actions.

use eframe::egui;
use pulse_core::actions::ActionKind;
use pulse_core::fold::CardId;
use pulse_scene::act::nicer;
use pulse_scene::keys::{Command, Key, KeyMode, apply_view, map, set_expanded, want};
use pulse_scene::model::CardModel;
use pulse_scene::procrows::Folded;

use super::{View, step_focus};
use crate::keys::translate;

impl View {
    /// Applies this frame's key presses. True when the fold changed, so the caller rebuilds the
    /// card models before drawing.
    pub fn handle_keys(&mut self, ctx: &egui::Context, models: &[CardModel]) -> bool {
        // A focused search box owns the letters: `q` there is text, not Quit. A confirmation
        // owns every key: nothing behind it may act (FR-021).
        if self.dialog.is_open() || ctx.egui_wants_keyboard_input() {
            return false;
        }
        let cmds: Vec<(Key, Command)> = ctx.input(|i| {
            let keys = i.events.iter().filter_map(translate);
            keys.filter_map(|k| Some((k, map(k, KeyMode::Normal)?)))
                .collect()
        });
        let mut ids: Vec<CardId> = models.iter().map(|m| m.id).collect();
        ids.push(CardId::Processes);
        let mut changed = false;
        for (key, cmd) in cmds {
            let id = self.focus.id;
            match cmd {
                Command::FocusNext | Command::FocusPrev => {
                    let dir = if cmd == Command::FocusNext { 1 } else { -1 };
                    // Up and Down walk the process rows while that panel has the focus, and hand
                    // it on at either end; Tab always moves between cards.
                    let rows = matches!(key, Key::Up | Key::Down | Key::Char('j' | 'k'));
                    let in_panel = id == Some(CardId::Processes) && self.processes_open();
                    if !(rows && in_panel && self.procs.step_row(dir)) {
                        self.focus.id = step_focus(&ids, id, dir);
                        self.focus.reveal = true;
                    }
                }
                Command::Toggle | Command::Expand | Command::Collapse => {
                    changed |= self.fold_key(id, cmd);
                }
                Command::StartFilter => changed |= self.start_search(),
                Command::ToggleTheme => {
                    apply_view(cmd, &mut self.fold, &mut KeyMode::Normal);
                    crate::style::set_theme(ctx, self.fold.theme);
                    changed = true;
                }
                Command::SortBy(_) | Command::ToggleMode if self.processes_open() => {
                    apply_view(cmd, &mut self.fold, &mut KeyMode::Normal);
                    self.procs.mark_dirty();
                    changed = true;
                }
                Command::Signal(_) | Command::Renice => {
                    self.act_key(cmd);
                    continue;
                }
                Command::Quit => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    continue;
                }
                _ => continue,
            }
            self.focus.ring = true;
        }
        changed
    }

    /// Enter, Space and the arrows: the group under the keyboard row first while the process panel
    /// has the focus, the focused card otherwise, as in the terminal. True when a fold changed.
    fn fold_key(&mut self, id: Option<CardId>, cmd: Command) -> bool {
        if id == Some(CardId::Processes) && self.processes_open() {
            match self.procs.fold_key(&mut self.fold, cmd) {
                Folded::Group => return true,
                Folded::Held => return false,
                Folded::Card => {}
            }
        }
        set_expanded(&mut self.fold, id, want(cmd))
    }

    /// `/` opens the process panel if needed and puts the keyboard in its search box.
    fn start_search(&mut self) -> bool {
        let opened = !self.processes_open();
        if opened {
            self.fold.toggle_card(CardId::Processes);
        }
        // The box may be below the fold of a small window: bring the whole panel into view.
        self.focus.id = Some(CardId::Processes);
        self.reveal.request();
        self.procs.focus_search();
        opened
    }

    /// `x X z Z r` act on the selected process. A refusal is said in the toast, because a key has
    /// no disabled entry to explain it. With `--read-only` there is nothing to do (FR-023).
    fn act_key(&mut self, cmd: Command) {
        if !self.processes_open() || !self.dialog.enabled() {
            return;
        }
        let Some(s) = self.procs.selected_subject() else {
            return;
        };
        let kind = match cmd {
            Command::Signal(sig) => ActionKind::Signal(sig),
            _ => nicer(s.nice),
        };
        self.dialog.request(kind, &s);
    }

    /// After the panels: a row-menu choice becomes a confirmation, and the confirmation and the
    /// result are drawn on top of everything.
    pub(super) fn overlay(&mut self, ctx: &egui::Context) {
        if let Some((kind, s)) = self.procs.take_act() {
            self.dialog.request(kind, &s);
        }
        self.dialog.show(ctx);
    }
}
