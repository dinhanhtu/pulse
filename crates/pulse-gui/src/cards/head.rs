//! Title, subtitle and the big value at the top of a card.

use eframe::egui::{Align2, FontId, Painter, Pos2, Rect, text::LayoutJob, vec2};
use pulse_core::theme::Palette;
use pulse_scene::model::CardModel;

use super::layout::{VALUE_SIZE, fit_size};
use crate::style::color;

pub fn paint(p: &Painter, inner: Rect, m: &CardModel, pal: &Palette) {
    let (text, dim) = (color(pal.text), color(pal.text_dim));
    let title = p.layout_no_wrap(m.title.clone(), FontId::proportional(13.5), dim);
    let room = (inner.width() - title.size().x - 10.0).max(0.0);
    p.galley(inner.left_top(), title, dim);
    let mut job = LayoutJob::simple(m.subtitle.clone(), FontId::proportional(12.5), dim, room);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let sub = p.layout_job(job);
    p.galley(
        Pos2::new(inner.right() - sub.size().x, inner.top() + 1.0),
        sub,
        dim,
    );
    let at_base = p.layout_no_wrap(m.value.clone(), FontId::proportional(VALUE_SIZE), text);
    let size = fit_size(at_base.size().x, VALUE_SIZE, inner.width());
    p.text(
        inner.left_top() + vec2(0.0, 22.0),
        Align2::LEFT_TOP,
        &m.value,
        FontId::proportional(size),
        text,
    );
}
