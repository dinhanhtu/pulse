//! Data types of CT-002 that carry no logic: what both front ends read and draw.

use std::ops::Range;

use pulse_core::SeriesId;
use pulse_core::fold::CardId;
use pulse_core::theme::Token;

#[derive(Debug, Clone, PartialEq)]
pub enum ScaleMode {
    /// A fixed range such as percent: the scale never moves.
    Fixed(Range<f32>),
    /// Rates: the maximum follows the data with easing (see `ScaleState`).
    AutoRate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartSpec {
    pub series: SeriesId,
    pub scale: ScaleMode,
}

/// A per-core, per-disk, per-interface or per-sensor line inside an expanded card.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailRow {
    pub label: String,
    pub value: String,
    pub chart: Option<ChartSpec>,
    /// Colours the value; the same row also says it in words (FR-027). An empty `value` makes
    /// the row a note: its label takes the whole width, cut with an ellipsis.
    pub tone: Option<Token>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CardModel {
    pub id: CardId,
    pub title: String,
    pub value: String,
    pub subtitle: String,
    pub accent: Token,
    pub chart: Option<ChartSpec>,
    /// Filled only while the card is expanded, so a folded card costs no formatting.
    pub detail: Vec<DetailRow>,
    pub expanded: bool,
}
