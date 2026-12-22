//! Text cards (FE-019): the scene's `CardModel`s painted into a ratatui buffer, with the cells
//! of each chart left to the image drawn over them.

use pulse_scene::model::CardModel;
use pulse_scene::{Palette, Token};
use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::Rect as TuiRect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;

use crate::graphics::Rect;
use crate::layout::Slot;

pub(crate) fn color(pal: &Palette, t: Token) -> Color {
    let c = pal.get(t);
    Color::Rgb(c.0, c.1, c.2)
}

pub(crate) fn tui(r: Rect) -> TuiRect {
    TuiRect::new(r.x, r.y, r.w, r.h)
}

/// `images_live` marks chart cells so ratatui never rewrites them; before that they are painted
/// as card-coloured blanks, which also fills any sub-cell strip a sixel leaves.
pub fn paint(
    buf: &mut Buffer,
    slots: &[Slot],
    models: &[CardModel],
    pal: &Palette,
    images_live: bool,
) {
    buf.set_style(
        buf.area,
        Style::new()
            .bg(color(pal, Token::Bg))
            .fg(color(pal, Token::Text)),
    );
    let card_bg = Style::new().bg(color(pal, Token::Card));
    for (slot, m) in slots.iter().zip(models) {
        let c = slot.card;
        buf.set_style(tui(c), card_bg);
        let inner = usize::from(c.w.saturating_sub(2));
        let mark = detail::marker(m);
        let head = if mark.is_empty() {
            m.title.clone()
        } else {
            format!("{} {mark}", m.title)
        };
        let title_w = Line::from(head.as_str()).width().min(inner);
        let dim = card_bg.fg(color(pal, Token::TextDim));
        buf.set_stringn(c.x + 1, c.y, &head, inner, dim);
        let room = inner.saturating_sub(title_w + 1);
        let sub_w = Line::from(m.subtitle.as_str()).width().min(room);
        if sub_w > 0 {
            buf.set_stringn(c.x + c.w - 1 - sub_w as u16, c.y, &m.subtitle, sub_w, dim);
        }
        let value = card_bg
            .fg(color(pal, Token::Text))
            .add_modifier(Modifier::BOLD);
        buf.set_stringn(c.x + 1, c.y + 1, &m.value, inner, value);
        detail::paint_rows(buf, slot, m, card_bg, pal);
        if images_live && m.chart.is_some() {
            for y in slot.chart.y..slot.chart.y + slot.chart.h {
                for x in slot.chart.x..slot.chart.x + slot.chart.w {
                    buf[(x, y)].set_diff_option(CellDiffOption::Skip);
                }
            }
        }
    }
}

mod detail;
pub use detail::{DETAIL_MAX, card_height, paint_focus};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_detail;
#[cfg(test)]
mod tests_why;
