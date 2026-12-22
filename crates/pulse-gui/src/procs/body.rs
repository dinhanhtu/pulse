//! The open body of the panel: tool row, column heads and the row list.

use eframe::egui::{self, Align, Layout, Pos2, Rect, UiBuilder, vec2};
use pulse_core::fold::FoldState;
use pulse_core::theme::Palette;

use super::acts::Live;
use super::layout::{TOOL_GAP, body_height, cols, tool_y};
use super::rows::{self, Look};
use super::{ProcPanel, toolbar};
use crate::cards::PAD;
use crate::dialog::Dialog;

impl ProcPanel {
    pub(super) fn body(
        &mut self,
        ui: &mut egui::Ui,
        (fold, dialog): (&mut FoldState, &mut Dialog),
        pal: &Palette,
        rect: Rect,
        open: f32,
    ) -> bool {
        let inner_w = rect.width() - 2.0 * PAD;
        let full = Rect::from_min_size(
            Pos2::new(rect.left() + PAD, rect.top() + tool_y()),
            vec2(inner_w, body_height(self.rows.len())),
        );
        let builder = UiBuilder::new()
            .max_rect(full)
            .layout(Layout::top_down(Align::Min));
        let empty = self.empty_message(fold);
        let (cursor, reveal) = (self.acts.cursor_index(), self.acts.take_reveal());
        let (rows, focus, acts) = (&self.rows, &mut self.focus_search, &mut self.acts);
        let mut live = acts.live().then_some(Live { acts, dialog });
        let c = cols(inner_w);
        let mut changed = false;
        let mut clicked = None;
        ui.scope_builder(builder, |ui| {
            // The body is revealed by the growing surface, not squeezed into it.
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            ui.set_opacity(open);
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            changed |= toolbar::tools(ui, fold, pal, focus);
            ui.add_space(TOOL_GAP);
            changed |= toolbar::heads(ui, fold, pal, &c);
            let look = Look {
                pal,
                cols: &c,
                filtering: !fold.filter.is_empty(),
                cursor,
                reveal,
            };
            clicked = rows::show(ui, rows, &look, empty, &mut live);
        });
        if let Some(at) = clicked {
            fold.toggle_unit(&self.rows[at].unit);
            self.acts.place(at, &self.rows[at]);
            changed = true;
        }
        if changed {
            self.dirty = true;
        }
        changed
    }

    fn empty_message(&self, fold: &FoldState) -> &'static str {
        match (self.loaded, fold.filter.is_empty()) {
            (false, _) => "Reading processes...",
            (true, true) => "No processes",
            (true, false) => "No process matches",
        }
    }
}
