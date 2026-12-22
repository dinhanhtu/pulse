//! What the window shows, independent of eframe so the offscreen render draws the same thing.
//! It also owns the card focus and turns clicks and shared-key-map commands into fold changes.

use std::time::Instant;

use eframe::egui;
use pulse_core::History;
use pulse_core::fold::{CardId, FoldState};
use pulse_core::procs::ProcTable;
use pulse_core::theme::palette;
pub use pulse_scene::keys::step_focus;
use pulse_scene::model::CardModel;

use crate::cards::{CardPainter, Focus, openness};
use crate::dialog::Dialog;
use crate::glide::Glide;
use crate::procs::{Out, ProcPanel};
use crate::style::color;
use reveal::Reveal;

mod keys;
mod reveal;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_quit;
#[cfg(test)]
mod tests_theme;

pub struct View {
    pub fold: FoldState,
    cards: CardPainter,
    focus: Focus,
    pub(crate) procs: ProcPanel,
    pub(crate) dialog: Dialog,
    reveal: Reveal,
}

impl View {
    pub fn new(fold: FoldState) -> Self {
        Self {
            fold,
            cards: CardPainter::default(),
            focus: Focus::default(),
            procs: ProcPanel::default(),
            dialog: Dialog::new(false),
            reveal: Reveal::default(),
        }
    }

    /// Replaces the action dialog: `--read-only` builds it disabled and no row reaches an action (FR-023).
    pub fn with_dialog(mut self, dialog: Dialog) -> Self {
        self.procs.set_read_only(!dialog.enabled());
        self.dialog = dialog;
        self
    }

    /// The card the keyboard focus is on, for the key parity test (FR-032).
    pub fn focus_id(&self) -> Option<CardId> {
        self.focus.id
    }

    /// The process scan only runs while this is true (BL-008).
    pub fn processes_open(&self) -> bool {
        self.fold.is_expanded(CardId::Processes)
    }

    /// How often the panel's list updates; shown in its subtitle (CT-001 1.4).
    pub fn set_scan_period(&mut self, period: std::time::Duration) {
        self.procs.set_period(period);
    }

    /// The process panel, for what its rows and keyboard row say.
    pub fn procs(&self) -> &ProcPanel {
        &self.procs
    }

    /// Feeds the process panel the latest table (`None` while it is closed).
    pub fn sync_procs(&mut self, table: Option<&ProcTable>, new_scan: bool) {
        self.procs.sync(table, &mut self.fold, new_scan);
    }

    /// Draws the cards. True when a click changed the fold, so the caller rebuilds the models.
    pub fn overview(
        &mut self,
        ui: &mut egui::Ui,
        models: &[CardModel],
        hist: &History,
        glide: &Glide,
        now: Instant,
    ) -> bool {
        let pal = palette(self.fold.theme);
        self.cards.reduce_motion = self.fold.reduce_motion;
        let clock = ui.ctx().input(|i| i.time);
        let revealing = self.reveal.active(clock);
        self.focus.reveal |= revealing;
        let focus = self.focus;
        let frame = egui::Frame::new().fill(color(pal.bg)).inner_margin(16.0);
        let mut clicked = None;
        let mut panel = Out::default();
        let reduce = self.fold.reduce_motion;
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    clicked = self.cards.show(ui, models, (hist, pal, glide, now), focus);
                    ui.add_space(4.0);
                    let on = self.fold.is_expanded(CardId::Processes);
                    let open = openness(ui.ctx(), CardId::Processes, on, reduce);
                    panel =
                        self.procs
                            .show(ui, &mut self.fold, pal, (open, focus), &mut self.dialog);
                });
        });
        let loaded = self.procs.is_loaded();
        if let Some(wait) = self.reveal.observe(clock, panel.height, loaded, revealing) {
            ui.ctx().request_repaint_after(wait);
        }
        if panel.fold_changed && !self.fold.filter.is_empty() {
            // Matches open their units, so the panel grows with every letter typed.
            self.focus.id = Some(CardId::Processes);
            self.reveal.request();
        }
        self.overlay(ui.ctx());
        self.focus.reveal = false;
        let clicked = clicked.or(panel.header_clicked.then_some(CardId::Processes));
        let Some(id) = clicked else {
            return panel.fold_changed;
        };
        self.fold.toggle_card(id);
        self.focus = Focus {
            id: Some(id),
            ring: false,
            reveal: false,
        };
        true
    }
}
