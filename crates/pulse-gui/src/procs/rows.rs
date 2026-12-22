//! The list: one line per `ProcRow`, only the visible lines are laid out.

use std::sync::Arc;

use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align2, Color32, FontId, Galley, Painter, Pos2, Rect, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, Ui, vec2,
};
use pulse_core::theme::Palette;
use pulse_scene::format::{bytes, cpu_share};
use pulse_scene::procrows::{ProcRow, RowKind};

use super::acts::Live;
use super::layout::{Cols, INDENT, ROW_H, TRI_W, visible_rows};
use crate::style::color;

const SIZE: f32 = 13.0;

pub struct Look<'a> {
    pub pal: &'a Palette,
    pub cols: &'a Cols,
    /// While a search is on, groups are forced open and a click must not change the folds.
    pub filtering: bool,
    /// The row the keyboard is on, groups included; drawn with a ring whatever its kind.
    pub cursor: Option<usize>,
    /// A key moved it: scroll its row into view, drawn or not.
    pub reveal: bool,
}

/// A small filled triangle: pointing down when `open`, right otherwise.
pub fn triangle(p: &Painter, c: Pos2, open: bool, fill: Color32) {
    let pts = if open {
        [
            c + vec2(-4.0, -2.0),
            c + vec2(4.0, -2.0),
            c + vec2(0.0, 3.0),
        ]
    } else {
        [
            c + vec2(-2.0, -4.0),
            c + vec2(-2.0, 4.0),
            c + vec2(3.0, 0.0),
        ]
    };
    p.add(Shape::convex_polygon(pts.to_vec(), fill, Stroke::NONE));
}

/// One line no wider than `w`: what does not fit becomes an ellipsis, so a long unit name never
/// runs into the count column.
fn fit(p: &Painter, text: String, font: FontId, w: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text, font, Color32::PLACEHOLDER);
    job.wrap.max_width = w;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    p.layout_job(job)
}

// Returns the index of the group row that was clicked.
pub fn show(
    ui: &mut Ui,
    rows: &[ProcRow],
    look: &Look,
    empty: &str,
    live: &mut Option<Live>,
) -> Option<usize> {
    let h = visible_rows(rows.len()) as f32 * ROW_H;
    if rows.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        let dim = color(look.pal.text_dim);
        ui.painter().text(
            r.left_center() + vec2(4.0, 0.0),
            Align2::LEFT_CENTER,
            empty,
            FontId::proportional(SIZE),
            dim,
        );
        return None;
    }
    let mut hit = None;
    ScrollArea::vertical()
        .id_salt("procs-rows")
        .auto_shrink([false, false])
        .max_height(h)
        .show_rows(ui, ROW_H, rows.len(), |ui, range| {
            if let (true, Some(at)) = (look.reveal, look.cursor) {
                // Rows outside `range` are not laid out, so the target is worked out from where
                // the first one starts: the list has no spacing between rows.
                let first = ui.next_widget_position();
                let y = first.y + (at as f32 - range.start as f32) * ROW_H;
                let r =
                    Rect::from_min_size(Pos2::new(first.x, y), vec2(ui.available_width(), ROW_H));
                ui.scroll_to_rect(r, None);
            }
            for (at, r) in (range.start..).zip(&rows[range]) {
                hit = row(ui, (at, r), look, live).or(hit.take());
            }
        });
    hit
}

fn row(
    ui: &mut Ui,
    (at, r): (usize, &ProcRow),
    look: &Look,
    live: &mut Option<Live>,
) -> Option<usize> {
    let group = r.kind == RowKind::Group;
    let pick = !group && live.is_some();
    let sense = if (group && !look.filtering) || pick {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), sense);
    let (text, dim) = (color(look.pal.text), color(look.pal.text_dim));
    let p = ui.painter();
    if group {
        let hover = resp.hovered() && !look.filtering;
        let fill = color(look.pal.card_hover).gamma_multiply(if hover { 1.0 } else { 0.55 });
        p.rect_filled(rect, 6, fill);
    } else if look.cursor == Some(at) {
        p.rect_filled(rect, 6, color(look.pal.card_hover));
    }
    if look.cursor == Some(at) {
        // The outline is what a keyboard user follows: the fill alone is too close to the panel.
        let outline = Stroke::new(1.0, color(look.pal.focus));
        p.rect_stroke(rect, 6, outline, StrokeKind::Inside);
    }
    let c = look.cols;
    let x_at = |x: f32| rect.left() + x;
    let font = FontId::proportional(SIZE);
    let x0 = 4.0 + f32::from(r.depth) * INDENT;
    if group {
        triangle(
            p,
            Pos2::new(x_at(x0 + 6.0), rect.center().y),
            r.open == Some(true),
            dim,
        );
    }
    let label = match (r.pid, &c.pid) {
        (Some(pid), None) => format!("{}  {pid}", r.label),
        _ => r.label.clone(),
    };
    let name = Rect::from_min_max(
        Pos2::new(x_at(x0 + TRI_W), rect.top()),
        Pos2::new(x_at(c.name.end), rect.bottom()),
    );
    let g = fit(p, label, font.clone(), name.width());
    let top = Pos2::new(name.left(), rect.center().y - g.size().y / 2.0);
    p.galley(top, g, text);
    let right = |span: &std::ops::Range<f32>, s: String, col: Color32| {
        let pos = Pos2::new(x_at(span.end - 6.0), rect.center().y);
        p.text(pos, Align2::RIGHT_CENTER, s, font.clone(), col);
    };
    if group {
        right(&c.count, r.count.to_string(), dim);
    }
    if let (Some(span), Some(pid)) = (&c.pid, r.pid) {
        right(span, pid.to_string(), dim);
    }
    if let Some(span) = &c.user {
        right(span, r.user.clone(), dim);
    }
    right(&c.cpu, cpu_share(r.cpu), text);
    right(&c.mem, bytes(r.mem), text);
    if let Some(l) = live.as_mut().filter(|_| pick) {
        l.acts.interact(l.dialog, &resp, (at, r));
    }
    (group && resp.clicked() && !look.filtering).then_some(at)
}
