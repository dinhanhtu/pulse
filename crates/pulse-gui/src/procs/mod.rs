//! The process panel (FR-018, FR-019): a full-width surface whose header folds it, and whose
//! body lists processes grouped by cgroup unit or flat, with sort heads and a search box.
//! The rows come from `pulse-scene`, so the terminal front end shows the same list.

use eframe::egui::{self, CornerRadius, Rect, Sense, Stroke, StrokeKind, vec2};
use pulse_core::actions::ActionKind;
use pulse_core::fold::{CardId, FoldState};
use pulse_core::procs::users::UserNames;
use pulse_core::procs::{ProcTable, UnitNode};
use pulse_core::theme::{Palette, Token};
use pulse_scene::procrows::{ProcRow, proc_rows, seed_units};

use crate::cards::{Focus, GAP, PAD, RING_W, head};
use crate::dialog::{Dialog, Subject};
use crate::style::color;
use acts::Acts;
use layout::{head_height, panel_height};

mod acts;
mod body;
mod header;
mod keys;
mod layout;
mod rows;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_actions;
#[cfg(test)]
mod tests_group_keys;
#[cfg(test)]
mod tests_ink;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_period;
#[cfg(test)]
mod tests_rig;
#[cfg(test)]
mod tests_rig_ext;
#[cfg(test)]
mod tests_row_keys;
#[cfg(test)]
mod tests_seed;
#[cfg(test)]
mod tests_text;
#[cfg(test)]
mod tests_ui;
mod toolbar;

#[derive(Default)]
pub struct ProcPanel {
    rows: Vec<ProcRow>,
    users: Option<UserNames>,
    dirty: bool,
    loaded: bool,
    totals: (usize, usize),
    focus_search: bool,
    /// How often the scan runs, for the subtitle; unknown until the app says.
    period: Option<std::time::Duration>,
    acts: Acts,
    #[cfg(test)]
    rect: Option<Rect>,
}

/// What the panel changed this frame.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Out {
    pub header_clicked: bool,
    pub fold_changed: bool,
    pub height: f32,
}

fn units(n: &UnitNode) -> usize {
    n.children.iter().map(|c| 1 + units(c)).sum()
}

impl ProcPanel {
    /// The fold, sort, mode or filter changed: rows are rebuilt on the next `sync`.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn set_period(&mut self, period: std::time::Duration) {
        self.period = Some(period);
    }

    pub fn set_read_only(&mut self, read_only: bool) {
        self.acts.set_read_only(read_only);
    }

    /// The action a row menu chose this frame.
    pub fn take_act(&mut self) -> Option<(ActionKind, Subject)> {
        self.acts.take_act()
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    /// The next frame puts the keyboard in the search box.
    pub fn focus_search(&mut self) {
        self.focus_search = true;
    }

    /// Rebuilds the rows after a new scan or a changed view. `table` is `None` while the
    /// panel is closed: the scan only runs while it is shown (BL-008).
    pub fn sync(&mut self, table: Option<&ProcTable>, fold: &mut FoldState, new_scan: bool) {
        let Some(t) = table else {
            // Closed: the keyboard row goes with the panel, as the terminal drops its whole list.
            self.acts.leave();
            return;
        };
        seed_units(fold, t);
        if new_scan || self.dirty || !self.loaded {
            let users = self.users.get_or_insert_with(UserNames::load);
            self.rows = proc_rows(t, fold, users);
            self.acts.track(t);
            self.acts.refind(&self.rows);
            self.totals = (t.entries.len(), units(&t.tree));
            (self.loaded, self.dirty) = (true, false);
        }
    }

    /// Draws the panel `open` (0 folded .. 1 open) tall at the current cursor.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        fold: &mut FoldState,
        pal: &Palette,
        look: (f32, Focus),
        dialog: &mut Dialog,
    ) -> Out {
        let (open, focus) = look;
        if open == 0.0 && !fold.is_expanded(CardId::Processes) {
            // Folded for good: the next opening must not flash the old list.
            self.rows.clear();
            self.loaded = false;
        }
        let mut out = Out::default();
        let w = ui.available_width();
        let h = panel_height(self.rows.len(), open);
        let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        #[cfg(test)]
        {
            self.rect = Some(rect);
        }
        let head_rect = Rect::from_min_size(rect.min, vec2(w, head_height()));
        let resp = ui.interact(head_rect, ui.make_persistent_id("procs-head"), Sense::CLICK);
        out.header_clicked = resp.clicked();
        out.height = h;
        let p = ui.painter_at(rect);
        p.rect_filled(rect, CornerRadius::same(12), color(pal.get(Token::Card)));
        if resp.hovered() {
            let sharp = if open > 0.0 { 0 } else { 12 };
            let r = CornerRadius {
                nw: 12,
                ne: 12,
                sw: sharp,
                se: sharp,
            };
            p.rect_filled(head_rect, r, color(pal.get(Token::CardHover)));
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        head::paint(&p, head_rect.shrink(PAD), &self.header_model(), pal);
        if focus.id == Some(CardId::Processes) {
            if focus.ring {
                let ring = Stroke::new(RING_W, color(pal.get(Token::Focus)));
                let outer = rect.expand(RING_W / 2.0);
                ui.painter_at(rect.expand(RING_W + 1.0)).rect_stroke(
                    outer,
                    CornerRadius::same(13),
                    ring,
                    StrokeKind::Middle,
                );
            }
            if focus.reveal {
                let tall = rect.height() + 2.0 * GAP > ui.clip_rect().height();
                ui.scroll_to_rect(rect.expand(GAP), tall.then_some(egui::Align::Min));
            }
        }
        if open > 0.0 {
            out.fold_changed = self.body(ui, (fold, dialog), pal, rect, open);
        }
        out
    }
}
