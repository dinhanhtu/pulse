//! Drawing the panel (UI-005): head, toolbar, column heads and the visible rows. The numbers
//! are `format::cpu_share` and `format::bytes`, the same as the window's.

use pulse_core::fold::{CardId, FoldState, ProcMode, SortKey};
use pulse_scene::keys::KeyMode;
use pulse_scene::procrows::{ProcRow, RowKind};
use pulse_scene::{Palette, Token, format};
use ratatui::buffer::Buffer;
use ratatui::style::{Modifier, Style};

use super::ProcPanel;
use crate::cards::{color, tui};
use crate::graphics::Rect;

pub struct View<'a> {
    pub panel: &'a ProcPanel,
    pub fold: &'a FoldState,
    pub mode: KeyMode,
    pub focused: bool,
}

/// Below this the PID and USER columns go, so the name keeps room.
const WIDE: u16 = 60;
const HEAD_ROWS: u16 = 3;

fn sort_name(k: SortKey) -> &'static str {
    match k {
        SortKey::Cpu => "cpu",
        SortKey::Mem => "mem",
        SortKey::Pid => "pid",
        SortKey::Name => "name",
        SortKey::User => "user",
    }
}

/// Right-aligned columns, rightmost first: (header, width, text of a row).
fn columns(w: u16) -> Vec<(&'static str, usize)> {
    let mut c = vec![("USER", 11), ("PID", 8), ("MEM", 9), ("CPU", 7)];
    if w < WIDE {
        c.drain(..2);
    }
    c.reverse();
    c
}

fn cells(r: &ProcRow, wide: bool) -> Vec<String> {
    let mut v = vec![format::cpu_share(r.cpu), format::bytes(r.mem)];
    if wide {
        v.push(r.pid.map(|p| p.to_string()).unwrap_or_default());
        v.push(if r.kind == RowKind::Process {
            r.user.clone()
        } else {
            String::new()
        });
    }
    v
}

/// Puts the right-aligned cells at the right edge, left to right; returns where they start.
fn put_cols(
    buf: &mut Buffer,
    a: Rect,
    y: u16,
    cols: &[(&str, usize)],
    texts: &[String],
    st: Style,
) -> u16 {
    let mut x = a.x + a.w;
    for ((_, w), t) in cols.iter().rev().zip(texts) {
        let w = (*w).min(usize::from(x - a.x));
        x -= w as u16;
        let t = t.chars().take(w - 1).collect::<String>();
        buf.set_stringn(x + (w - 1 - t.chars().count()) as u16, y, &t, w, st);
    }
    x
}

fn row_label(r: &ProcRow) -> String {
    let pad = " ".repeat(usize::from(r.depth) * 2);
    match (r.kind, r.open) {
        (RowKind::Group, Some(open)) => {
            let mark = if open { "\u{25be}" } else { "\u{25b8}" };
            format!("{pad}{mark} {} ({})", r.label, r.count)
        }
        _ => format!("{pad}  {}", r.label),
    }
}

pub fn paint(buf: &mut Buffer, a: Rect, v: &View, pal: &Palette) {
    if a.w < 8 || a.h == 0 {
        return;
    }
    let bg = Style::new()
        .bg(color(pal, Token::Card))
        .fg(color(pal, Token::Text));
    let dim = bg.fg(color(pal, Token::TextDim));
    buf.set_style(tui(a), bg);
    let open = v.fold.is_expanded(CardId::Processes);
    let head = format!("Processes {}", if open { "\u{25be}" } else { "\u{25b8}" });
    let head_st = if v.focused {
        bg.fg(color(pal, Token::Focus))
    } else {
        bg
    };
    buf.set_stringn(
        a.x + 1,
        a.y,
        &head,
        usize::from(a.w - 2),
        head_st.add_modifier(Modifier::BOLD),
    );
    if !open {
        buf.set_stringn(
            a.x + 1,
            a.y + 1,
            "Enter opens the list",
            usize::from(a.w - 2),
            dim,
        );
        return;
    }
    let (procs, units) = v.panel.totals();
    let sum = format!("{procs} processes \u{b7} {units} units");
    let sum_x = a.x + a.w.saturating_sub(sum.chars().count() as u16 + 1);
    buf.set_stringn(sum_x, a.y, &sum, usize::from(a.w - 2), dim);
    if a.h <= 1 {
        return;
    }
    toolbar(buf, a, v, bg, dim);
    if a.h <= HEAD_ROWS {
        return;
    }
    let wide = a.w >= WIDE;
    let cols = columns(a.w);
    let heads: Vec<String> = cols.iter().map(|c| c.0.to_owned()).collect();
    let edge = put_cols(buf, a, a.y + 2, &cols, &heads, dim);
    buf.set_stringn(
        a.x + 1,
        a.y + 2,
        "NAME",
        usize::from(edge.saturating_sub(a.x + 2)),
        dim,
    );
    let room = a.h - HEAD_ROWS;
    for (y, i) in (a.y + HEAD_ROWS..).zip(v.panel.window(usize::from(room))) {
        let r = &v.panel.rows()[i];
        let at = v.panel.cursor_row().is_some_and(|c| std::ptr::eq(c, r));
        let line = Rect { y, h: 1, ..a };
        let st = if at {
            let hover = bg
                .bg(color(pal, Token::CardHover))
                .add_modifier(Modifier::BOLD);
            buf.set_style(tui(line), hover);
            hover
        } else {
            bg
        };
        let edge = put_cols(buf, a, y, &cols, &cells(r, wide), st);
        buf.set_stringn(
            a.x + 1,
            y,
            row_label(r),
            usize::from(edge.saturating_sub(a.x + 2)),
            st,
        );
        if at && v.focused {
            let cell = &mut buf[(a.x, y)];
            cell.set_symbol("\u{258c}");
            cell.set_fg(color(pal, Token::Focus));
        }
    }
}

fn toolbar(buf: &mut Buffer, a: Rect, v: &View, bg: Style, dim: Style) {
    let arrow = if v.fold.sort_desc {
        '\u{25be}'
    } else {
        '\u{25b4}'
    };
    let mode = match v.fold.proc_mode {
        ProcMode::Grouped => "grouped",
        ProcMode::Flat => "flat",
    };
    let find = match (v.fold.filter.is_empty(), v.mode) {
        (true, KeyMode::Normal) => "/ search".to_owned(),
        (_, KeyMode::Filter) => format!("/ {}\u{2588}", v.fold.filter),
        _ => format!("/ {}", v.fold.filter),
    };
    let line = format!(
        "{mode} \u{b7} {}{arrow} \u{b7} {find}",
        sort_name(v.fold.sort)
    );
    let st = if v.mode == KeyMode::Filter { bg } else { dim };
    buf.set_stringn(a.x + 1, a.y + 1, line, usize::from(a.w - 2), st);
}
