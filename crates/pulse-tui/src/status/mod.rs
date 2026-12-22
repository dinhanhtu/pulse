//! The last row: the result of an action, or the keys that make sense right now (FR-032).

use pulse_scene::keys::KeyMode;
use pulse_scene::{Palette, Token};
use ratatui::buffer::Buffer;
use ratatui::style::Style;

use crate::cards::{color, tui};
use crate::graphics::Rect;

pub struct Status<'a> {
    pub toast: Option<&'a str>,
    pub mode: KeyMode,
    pub dialog: bool,
    /// The process panel is open and has the focus.
    pub in_panel: bool,
    /// False with `--read-only`: the action keys are not advertised, and not bound either.
    pub actions: bool,
}

pub fn text(s: &Status) -> String {
    if let Some(t) = s.toast {
        return t.to_owned();
    }
    let keys = match (s.dialog, s.mode, s.in_panel, s.actions) {
        (true, ..) => "y confirm \u{b7} n/Esc cancel \u{b7} \u{2190}\u{2192} switch",
        (_, KeyMode::Filter, ..) => "type to search \u{b7} Enter keep \u{b7} Esc clear",
        (_, _, true, true) => {
            "\u{2191}\u{2193} select \u{b7} x term \u{b7} X kill \u{b7} z stop \u{b7} Z cont \u{b7} r renice \u{b7} / search \u{b7} f view \u{b7} c m p n u sort \u{b7} q quit"
        }
        (_, _, true, false) => {
            "\u{2191}\u{2193} select \u{b7} / search \u{b7} f view \u{b7} c m p n u sort \u{b7} read-only \u{b7} q quit"
        }
        _ => "Tab focus \u{b7} Enter fold \u{b7} / search \u{b7} t theme \u{b7} q quit",
    };
    keys.to_owned()
}

pub fn paint(buf: &mut Buffer, row: Rect, s: &Status, pal: &Palette) {
    if row.h == 0 {
        return;
    }
    let st = Style::new().bg(color(pal, Token::Bg)).fg(color(
        pal,
        if s.toast.is_some() {
            Token::Text
        } else {
            Token::TextDim
        },
    ));
    buf.set_style(tui(row), st);
    buf.set_stringn(
        row.x + 1,
        row.y,
        text(s),
        usize::from(row.w.saturating_sub(2)),
        st,
    );
}

#[cfg(test)]
mod tests;
