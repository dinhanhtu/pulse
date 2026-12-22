//! Drawing: the modal confirmation and the result toast.

use std::time::Duration;

use eframe::egui::{self, Align2, Area, Frame, Id, IdSalt, Modal, Order};
use pulse_scene::act::verb;

use super::{Dialog, TOAST_SECS};

impl Dialog {
    /// Draws whatever is pending; call once per frame after the panels so it lies on top.
    pub fn show(&mut self, ctx: &egui::Context) {
        self.confirmation(ctx);
        self.toast(ctx);
    }

    fn confirmation(&mut self, ctx: &egui::Context) {
        let Some(p) = self.gate.pending() else {
            return;
        };
        let (text, verb) = (p.describe(), verb(p.kind));
        let fresh = std::mem::take(&mut self.fresh);
        let mut confirmed = None;
        let modal = Modal::new(Id::unique(IdSalt::new("pulse-confirm"))).show(ctx, |ui| {
            ui.set_max_width(320.0);
            ui.heading("Confirm");
            ui.add_space(6.0);
            ui.label(text);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let cancel = ui.button("Cancel");
                if fresh {
                    cancel.request_focus();
                }
                if cancel.clicked() {
                    confirmed = Some(false);
                }
                if ui.button(verb).clicked() {
                    confirmed = Some(true);
                }
            });
        });
        match confirmed {
            Some(true) => self.confirm(),
            Some(false) => self.cancel(),
            None if modal.should_close() => self.cancel(),
            None => {}
        }
    }

    fn toast(&mut self, ctx: &egui::Context) {
        let Some(t) = &mut self.toast else { return };
        let now = ctx.input(|i| i.time);
        let left = TOAST_SECS - (now - *t.born.get_or_insert(now));
        if left <= 0.0 {
            self.toast = None;
            return;
        }
        Area::new(Id::unique(IdSalt::new("pulse-toast")))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -16.0])
            .order(Order::Tooltip)
            .interactable(false)
            .show(ctx, |ui| {
                Frame::popup(ui.style()).show(ui, |ui| ui.label(&t.text));
            });
        ctx.request_repaint_after(Duration::from_secs_f64(left));
    }
}
