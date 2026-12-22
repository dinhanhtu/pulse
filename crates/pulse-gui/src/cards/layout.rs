//! Pure layout numbers: columns, card heights and the text-fit rule.

use super::detail;

pub const PAD: f32 = 14.0;
pub const GAP: f32 = 12.0;
pub const CHART_H: f32 = 44.0;
pub(super) const MIN_COLUMN_W: f32 = 300.0;
pub(super) const MAX_COLUMNS: usize = 3;
pub(super) const TEXT_BLOCK_H: f32 = 58.0;
pub(super) const CHART_GAP: f32 = 8.0;
pub(super) const VALUE_SIZE: f32 = 26.0;
pub const MIN_VALUE: f32 = 14.0;
/// UI-004: expand and collapse take about this long, eased, in wall-clock time.
pub const EXPAND_SECS: f32 = 0.3;
pub(crate) const RING_W: f32 = 2.0;

pub fn columns(avail: f32) -> usize {
    (((avail + GAP) / (MIN_COLUMN_W + GAP)).floor() as usize).clamp(1, MAX_COLUMNS)
}

pub fn column_width(avail: f32, cols: usize) -> f32 {
    (avail - GAP * (cols as f32 - 1.0)) / cols as f32
}

/// Height of a folded card.
pub fn card_height(has_chart: bool) -> f32 {
    let text = 2.0 * PAD + TEXT_BLOCK_H;
    if has_chart {
        text + CHART_GAP + CHART_H
    } else {
        text
    }
}

/// Height of a card that is `open` (0.0 folded .. 1.0 fully expanded) and has `rows` detail rows.
pub fn open_height(has_chart: bool, rows: usize, open: f32) -> f32 {
    card_height(has_chart) + open * detail::height(rows)
}

/// Font size at which text measuring `width_at_base` at `base` fits `avail`.
pub fn fit_size(width_at_base: f32, base: f32, avail: f32) -> f32 {
    if width_at_base <= avail {
        base
    } else {
        (base * avail / width_at_base).max(MIN_VALUE)
    }
}
