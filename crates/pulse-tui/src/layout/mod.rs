//! Cell layout (FE-019, FE-022): the card grid, the process panel under it and a status row, in
//! whole grid rows so a chart image is never cut by the screen edge.

use crate::graphics::Rect;

pub const CARD_H: u16 = 8;
pub const MIN_CARD_W: u16 = 36;
pub const MAX_COLS: u16 = 3;
pub const GAP: u16 = 1;
/// Rows 0 and 1 are title and value; the chart sits below them with a spare row under it,
/// because a kitty image placed against the last row would scroll the screen.
pub const CHART_TOP: u16 = 2;
pub const CHART_H: u16 = 5;
/// Below this the cards, panel and status row cannot all be shown: one card, the panel head
/// and the status row need 8 + 6 + 1 rows (FR-028).
pub const MIN_COLS: u16 = 40;
pub const MIN_ROWS: u16 = 15;
/// A folded panel is its title and one summary line.
pub const PANEL_FOLDED: u16 = 2;
/// The least an open panel gets (head, toolbar, column heads and some rows).
pub const PANEL_MIN: u16 = 6;
/// What an open panel asks for when it has the focus.
pub const PANEL_WANT: u16 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub card: Rect,
    pub chart: Rect,
}

/// What the focus needs to see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    #[default]
    None,
    Card(usize),
    Panel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Want {
    pub panel_open: bool,
    pub anchor: Anchor,
    /// The first card shown last time: the scroll stays put while the focus is still visible.
    pub first: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Layout {
    /// Index of the card in `slots[0]`; the others follow it.
    pub first: usize,
    pub slots: Vec<Slot>,
    pub panel: Rect,
    pub status: Rect,
    pub too_small: bool,
}

/// `heights` is each card's wanted height (8 folded). Cards that do not fit are scrolled out of
/// view, not squeezed.
pub fn plan(cols: u16, rows: u16, heights: &[u16], want: Want) -> Layout {
    plan_inner(cols, rows, heights, want, false)
}

/// Like `plan`, but gives the last card (e.g. `Why slow?`) its own full-width row.
pub fn plan_wide_tail(cols: u16, rows: u16, heights: &[u16], want: Want) -> Layout {
    plan_inner(cols, rows, heights, want, true)
}

fn plan_inner(cols: u16, rows: u16, heights: &[u16], want: Want, wide_tail: bool) -> Layout {
    if cols < MIN_COLS || rows < MIN_ROWS {
        return Layout {
            too_small: true,
            ..Layout::default()
        };
    }
    let k = usize::from(((cols + GAP) / (MIN_CARD_W + GAP)).clamp(1, MAX_COLS));
    let w = (cols - GAP * (k as u16 - 1)) / k as u16;
    let body = rows - 1;
    let cap = body - PANEL_MIN;
    let tail = usize::from(wide_tail && !heights.is_empty());
    let grid_len = heights.len() - tail;
    let mut rows_meta: Vec<(usize, usize, bool)> = (0..grid_len)
        .step_by(k)
        .map(|s| (s, (grid_len - s).min(k), false))
        .collect();
    if tail == 1 {
        rows_meta.push((grid_len, 1, true));
    }
    let grid: Vec<u16> = rows_meta
        .iter()
        .map(|&(s, n, _)| {
            heights[s..s + n]
                .iter()
                .map(|h| (*h).clamp(CARD_H, cap))
                .max()
                .unwrap_or(CARD_H)
        })
        .collect();
    let need = match (want.panel_open, want.anchor) {
        (false, _) => PANEL_FOLDED,
        (true, Anchor::Panel) => PANEL_WANT,
        (true, _) => PANEL_MIN,
    };
    let avail = body - need;
    let fit = |from: usize| {
        let mut sum = 0;
        grid[from..]
            .iter()
            .take_while(|h| {
                sum += **h;
                sum <= avail
            })
            .count()
    };
    let row_of = |idx: usize| {
        rows_meta
            .iter()
            .position(|&(s, n, _)| idx < s + n)
            .unwrap_or(rows_meta.len().saturating_sub(1))
    };
    let mut first = row_of(want.first);
    match want.anchor {
        Anchor::Card(i) if row_of(i) < first => first = row_of(i),
        Anchor::Card(i) => {
            let row = row_of(i);
            while row >= first + fit(first) && first < row {
                first += 1;
            }
        }
        // The panel sits right under the last grid row: scroll until the tail fits.
        Anchor::Panel if want.panel_open => {
            while first < grid.len() && grid[first..].iter().sum::<u16>() > avail {
                first += 1;
            }
        }
        _ => {}
    }
    // After a resize the old scroll can leave blank rows under the cards.
    while first > 0 && grid[first - 1..].iter().sum::<u16>() <= avail {
        first -= 1;
    }
    let shown = fit(first).min(grid.len() - first.min(grid.len()));
    let mut slots = Vec::new();
    let mut y = 0;
    for (r, h) in grid[first..first + shown].iter().enumerate() {
        let (_, in_row, wide) = rows_meta[first + r];
        let cw = if wide { cols } else { w };
        for c in 0..in_row {
            let x = c as u16 * (cw + GAP);
            slots.push(Slot {
                card: Rect { x, y, w: cw, h: *h },
                chart: Rect {
                    x: x + 1,
                    y: y + CHART_TOP,
                    w: cw - 2,
                    h: CHART_H,
                },
            });
        }
        y += h;
    }
    let left = body - y;
    let ph = if want.panel_open {
        left
    } else {
        PANEL_FOLDED.min(left)
    };
    let first_card = rows_meta.get(first).map_or(0, |r| r.0);
    Layout {
        first: first_card,
        slots,
        panel: Rect {
            x: 0,
            y,
            w: cols,
            h: ph,
        },
        status: Rect {
            x: 0,
            y: rows - 1,
            w: cols,
            h: 1,
        },
        too_small: false,
    }
}

pub mod small;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_small;
