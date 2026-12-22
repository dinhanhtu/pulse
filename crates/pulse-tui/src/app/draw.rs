//! One frame of text: cards, process panel, confirmation and status row (charts are images, sent
//! apart from this).

use std::time::Instant;

use pulse_core::fold::CardId;
use pulse_scene::Palette;
use pulse_scene::model::CardModel;
use ratatui::buffer::Buffer;

use crate::cards::{paint, paint_focus};
use crate::dialog::paint::paint as paint_dialog;
use crate::layout::{Layout, small};
use crate::procs::paint::{View, paint as paint_procs};
use crate::status::{Status, paint as paint_status};
use crate::ui::Ui;

/// `models` are all cards; the layout says which of them are on screen.
pub(super) fn scene(
    buf: &mut Buffer,
    lay: &Layout,
    ui: &Ui,
    models: &[CardModel],
    pal: &Palette,
    live: bool,
    now: Instant,
) {
    if lay.too_small {
        small::paint(buf, pal);
        return;
    }
    let shown = &models[lay.first.min(models.len())..];
    paint(buf, &lay.slots, shown, pal, live);
    paint_focus(buf, &lay.slots, shown, pal, ui.focus);
    let view = View {
        panel: &ui.procs,
        fold: &ui.fold,
        mode: ui.mode,
        focused: ui.focus == Some(CardId::Processes),
    };
    paint_procs(buf, lay.panel, &view, pal);
    // Inside the panel's rows, so a chart image is never under the box.
    if ui.dialog.is_open() {
        paint_dialog(buf, lay.panel, &ui.dialog, pal);
    }
    let status = Status {
        toast: ui.dialog.toast(now),
        mode: ui.mode,
        dialog: ui.dialog.is_open(),
        in_panel: ui.in_panel(),
        actions: ui.dialog.enabled(),
    };
    paint_status(buf, lay.status, &status, pal);
}

#[cfg(test)]
mod tests;
