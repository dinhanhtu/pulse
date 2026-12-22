//! The tool row (grouped/flat switch and search box) and the sortable column heads.

use std::ops::Range;

use eframe::egui::{Align, Align2, FontId, Id, Key, Layout, Rect, Sense, TextEdit, Ui, pos2, vec2};
use pulse_core::fold::{FoldState, ProcMode, SortKey};
use pulse_core::theme::Palette;

use super::layout::{COLHEAD_H, Cols, TOOL_H, TRI_W, head_hint};
use super::rows::triangle;
use crate::style::color;

const SIZE: f32 = 12.5;
const PILL_W: f32 = 70.0;

/// Label, key, column (absent when the width hides it), right-aligned.
type Cell<'a> = (&'a str, SortKey, Option<&'a Range<f32>>, bool);

pub fn filter_id(ui: &Ui) -> Id {
    ui.make_persistent_id("procs-filter")
}

/// True when the mode or the filter text changed. `focus` asks for the search box to take the
/// keyboard once.
pub fn tools(ui: &mut Ui, fold: &mut FoldState, pal: &Palette, focus: &mut bool) -> bool {
    let mut changed = false;
    let size = vec2(ui.available_width(), TOOL_H);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (label, mode) in [("Grouped", ProcMode::Grouped), ("Flat", ProcMode::Flat)] {
            let (rect, resp) = ui.allocate_exact_size(vec2(PILL_W, 24.0), Sense::click());
            let on = fold.proc_mode == mode;
            if resp.hovered() || on {
                let a = if on { 1.0 } else { 0.5 };
                let fill = color(pal.card_hover).gamma_multiply(a);
                ui.painter().rect_filled(rect, 12, fill);
            }
            let ink = if on { pal.text } else { pal.text_dim };
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(SIZE),
                color(ink),
            );
            if resp.clicked() && !on {
                fold.proc_mode = mode;
                changed = true;
            }
        }
        ui.add_space(8.0);
        let edit = TextEdit::singleline(&mut fold.filter)
            .id(filter_id(ui))
            .hint_text("Search name, command, unit, user")
            .desired_width(ui.available_width());
        let resp = ui.add(edit);
        if std::mem::take(focus) {
            resp.request_focus();
        }
        changed |= resp.changed();
        let esc = ui.input(|i| i.key_pressed(Key::Escape));
        if esc && (resp.has_focus() || resp.lost_focus()) {
            changed |= !fold.filter.is_empty();
            fold.filter.clear();
            resp.surrender_focus();
        }
    });
    changed
}

/// Clicking the head of the sorted column flips the direction, another one sorts by it.
pub fn heads(ui: &mut Ui, fold: &mut FoldState, pal: &Palette, cols: &Cols) -> bool {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), COLHEAD_H), Sense::hover());
    let cells: [Cell; 5] = [
        ("Name", SortKey::Name, Some(&cols.name), false),
        ("PID", SortKey::Pid, cols.pid.as_ref(), true),
        ("User", SortKey::User, cols.user.as_ref(), true),
        ("CPU", SortKey::Cpu, Some(&cols.cpu), true),
        ("Memory", SortKey::Mem, Some(&cols.mem), true),
    ];
    let mut clicked = None;
    for (label, key, span, right) in cells {
        let Some(span) = span else { continue };
        let lo = if right { span.start } else { TRI_W };
        let rect = Rect::from_min_max(
            pos2(row.left() + lo, row.top()),
            pos2(row.left() + span.end, row.bottom()),
        );
        let resp = ui.interact(
            rect,
            ui.make_persistent_id(("procs-sort", label)),
            Sense::click(),
        );
        let resp = match head_hint(key, fold.proc_mode) {
            Some(hint) => resp.on_hover_text(hint),
            None => resp,
        };
        let active = fold.sort == key;
        let ink = color(if active || resp.hovered() {
            pal.text
        } else {
            pal.text_dim
        });
        let font = FontId::proportional(SIZE);
        let (align, x) = if right {
            (Align2::RIGHT_CENTER, rect.right() - 6.0)
        } else {
            (Align2::LEFT_CENTER, rect.left())
        };
        let galley = ui
            .painter()
            .text(pos2(x, rect.center().y), align, label, font, ink);
        if active {
            let ax = if right {
                galley.left() - 8.0
            } else {
                galley.right() + 8.0
            };
            triangle(ui.painter(), pos2(ax, rect.center().y), fold.sort_desc, ink);
        }
        if resp.clicked() {
            clicked = Some(key);
        }
    }
    if fold.proc_mode == ProcMode::Grouped {
        // Not sortable: a count is not a column the sort keys know.
        let font = FontId::proportional(SIZE);
        let at = pos2(row.left() + cols.count.end - 6.0, row.center().y);
        let dim = color(pal.text_dim);
        ui.painter()
            .text(at, Align2::RIGHT_CENTER, "Procs", font, dim);
    }
    if let Some(k) = clicked {
        fold.set_sort(k);
    }
    clicked.is_some()
}
