//! What a card shows beyond its chart: the fold marker, the open detail rows (text only here:
//! a chart per row would multiply the images) and the focus bar.

use pulse_scene::model::CardModel;
use pulse_scene::{CardId, Palette, Token};
use ratatui::buffer::Buffer;
use ratatui::style::Style;
use ratatui::text::Line;

use super::{color, tui};
use crate::layout::{CARD_H, Slot};

/// Rows of an open card at most, the "+N more" line included.
pub const DETAIL_MAX: u16 = 8;
/// The "Why slow?" card is a short report, not a list of cores: three findings need these.
pub const WHY_DETAIL_MAX: u16 = 16;

fn detail_max(m: &CardModel) -> u16 {
    if m.id == CardId::Why {
        WHY_DETAIL_MAX
    } else {
        DETAIL_MAX
    }
}

/// Where the open detail starts: under the chart, or straight under the value when there is no
/// chart (title and value are rows 0 and 1), so a text card has no blank band in the middle.
fn top(m: &CardModel) -> u16 {
    if m.chart.is_some() { CARD_H } else { 2 }
}

/// A card is as tall as its open detail, so the layout can give it exactly that (the grid never
/// goes below `CARD_H`).
pub fn card_height(m: &CardModel) -> u16 {
    let rows = if m.expanded { m.detail.len() } else { 0 };
    top(m) + u16::try_from(rows).unwrap_or(u16::MAX).min(detail_max(m))
}

/// `▸` closed, `▾` open; nothing when the card has no detail to open.
pub fn marker(m: &CardModel) -> &'static str {
    match (m.detail.is_empty(), m.expanded) {
        (true, _) => "",
        (false, false) => "\u{25b8}",
        (false, true) => "\u{25be}",
    }
}

/// Detail rows under the chart: label left, value right. What the card is too short for is
/// replaced by a count, so a cut list never looks complete.
pub fn paint_rows(buf: &mut Buffer, s: &Slot, m: &CardModel, bg: Style, pal: &Palette) {
    let c = s.card;
    let top = top(m);
    let avail = usize::from(c.h.saturating_sub(top));
    if !m.expanded || avail == 0 {
        return;
    }
    let inner = usize::from(c.w.saturating_sub(2));
    let dim = bg.fg(color(pal, Token::TextDim));
    let text = bg.fg(color(pal, Token::Text));
    let shown = if m.detail.len() > avail {
        avail - 1
    } else {
        m.detail.len()
    };
    for (i, d) in m.detail.iter().take(shown).enumerate() {
        let y = c.y + top + i as u16;
        if d.value.is_empty() {
            note(buf, (c.x + 1, y), &d.label, inner, dim);
            continue;
        }
        buf.set_stringn(c.x + 1, y, &d.label, inner, dim);
        let label_w = Line::from(d.label.as_str()).width();
        let room = inner.saturating_sub(label_w + 1);
        let w = Line::from(d.value.as_str()).width().min(room);
        let tone = d.tone.map_or(text, |t| bg.fg(color(pal, t)));
        buf.set_stringn(c.x + c.w - 1 - w as u16, y, &d.value, w, tone);
    }
    if shown < m.detail.len() {
        let y = c.y + top + shown as u16;
        let rest = format!("+{} more", m.detail.len() - shown);
        buf.set_stringn(c.x + 1, y, rest, inner, dim);
    }
}

/// A sentence on its own row: what does not fit ends in an ellipsis instead of being cut.
fn note(buf: &mut Buffer, at: (u16, u16), text: &str, width: usize, style: Style) {
    if Line::from(text).width() <= width {
        buf.set_stringn(at.0, at.1, text, width, style);
        return;
    }
    let (x, _) = buf.set_stringn(at.0, at.1, text, width.saturating_sub(1), style);
    buf[(x, at.1)].set_symbol("\u{2026}").set_style(style);
}

/// A bar of the focus colour down the left edge of the focused card, and its title in that colour
/// too (UI-011): a text cell has no outline, and the edge column is card padding.
pub fn paint_focus(
    buf: &mut Buffer,
    slots: &[Slot],
    models: &[CardModel],
    pal: &Palette,
    focus: Option<CardId>,
) {
    let Some(f) = focus else { return };
    let ring = Style::new().fg(color(pal, Token::Focus));
    for (s, _) in slots.iter().zip(models).filter(|(_, m)| m.id == f) {
        let c = s.card;
        for y in c.y..c.y + c.h {
            let cell = &mut buf[(c.x, y)];
            cell.set_symbol("\u{258c}");
            cell.set_style(ring);
        }
        buf.set_style(tui(crate::graphics::Rect { h: 1, ..c }), ring);
    }
}
