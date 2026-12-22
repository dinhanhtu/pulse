//! The confirmation box, drawn inside the panel's area: the cards, and so the chart images,
//! are never under it.

use pulse_scene::{Palette, Token};
use ratatui::buffer::Buffer;
use ratatui::style::{Modifier, Style};

use super::Dialog;
use crate::cards::{color, tui};
use crate::graphics::Rect;

const MAX_W: u16 = 64;
/// Title, up to three lines of text, the buttons and the key hints.
const HEIGHT: u16 = 6;

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match out.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= width => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_owned()),
        }
    }
    out
}

pub fn paint(buf: &mut Buffer, area: Rect, d: &Dialog, pal: &Palette) {
    let Some(text) = d.describe() else { return };
    if area.w < 12 || area.h < 3 {
        return;
    }
    let (w, h) = (area.w.min(MAX_W), area.h.min(HEIGHT));
    let b = Rect {
        x: area.x + (area.w - w) / 2,
        y: area.y + (area.h - h) / 2,
        w,
        h,
    };
    let bg = Style::new()
        .bg(color(pal, Token::CardHover))
        .fg(color(pal, Token::Text));
    let dim = bg.fg(color(pal, Token::TextDim));
    buf.set_style(tui(b), bg);
    let inner = usize::from(w - 2);
    let title = format!("Confirm: {}", d.verb());
    buf.set_stringn(b.x + 1, b.y, title, inner, bg.add_modifier(Modifier::BOLD));
    let (buttons, hint) = (b.y + h.min(HEIGHT).saturating_sub(2).max(1), b.y + h - 1);
    for (y, l) in (b.y + 1..buttons).zip(wrap(&text, inner)) {
        buf.set_stringn(b.x + 1, y, l, inner, bg);
    }
    let pick = |on: bool| {
        if on {
            bg.add_modifier(Modifier::REVERSED)
        } else {
            bg
        }
    };
    let cancel = "[ Cancel ]";
    let go = format!("[ {} ]", d.verb());
    buf.set_stringn(b.x + 1, buttons, cancel, inner, pick(!d.on_confirm()));
    let gx = b.x + 1 + cancel.len() as u16 + 2;
    buf.set_stringn(
        gx,
        buttons,
        go,
        usize::from(b.x + w - gx),
        pick(d.on_confirm()),
    );
    if hint > buttons {
        buf.set_stringn(
            b.x + 1,
            hint,
            "y confirm \u{b7} n or Esc cancel \u{b7} \u{2190}\u{2192} switch",
            inner,
            dim,
        );
    }
}
