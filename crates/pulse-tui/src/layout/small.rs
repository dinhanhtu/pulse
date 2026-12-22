//! The screen shown instead of the cards when the terminal is smaller than MIN_COLS x MIN_ROWS
//! (FR-028): say so and what size is needed, draw no image.

use pulse_scene::{Palette, Token};
use ratatui::buffer::Buffer;
use ratatui::style::Style;

use super::{MIN_COLS, MIN_ROWS};
use crate::cards::color;

pub fn message(cols: u16, rows: u16) -> Vec<String> {
    vec![
        "Terminal too small".to_owned(),
        format!("{cols}x{rows} cells, pulse needs {MIN_COLS}x{MIN_ROWS}"),
        "Make the window larger.".to_owned(),
    ]
}

/// Centred, and cut at the edge when even the message does not fit.
pub fn paint(buf: &mut Buffer, pal: &Palette) {
    let a = buf.area;
    let st = Style::new()
        .bg(color(pal, Token::Bg))
        .fg(color(pal, Token::Text));
    buf.set_style(a, st);
    let lines = message(a.width, a.height);
    let top = a.height.saturating_sub(lines.len() as u16) / 2;
    for (i, l) in lines.iter().enumerate().take(usize::from(a.height)) {
        let w = l.chars().count() as u16;
        let x = a.width.saturating_sub(w) / 2;
        buf.set_stringn(x, top + i as u16, l, usize::from(a.width - x), st);
    }
}
