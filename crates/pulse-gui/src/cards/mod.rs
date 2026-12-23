//! Card layout: a rounded surface per `CardModel` with a title, a value, a soft sparkline and,
//! while open, the detail rows. Layout numbers live here as pure functions so they can be
//! tested without a window.

use std::collections::HashMap;
use std::time::Instant;

use eframe::egui::{
    self, CornerRadius, CursorIcon, Id, IdSalt, Pos2, Rect, Sense, Stroke, StrokeKind,
    emath::easing,
};
use pulse_core::History;
use pulse_core::fold::CardId;
use pulse_core::theme::{Palette, Token};
use pulse_scene::model::CardModel;
use pulse_scene::scale::ScaleState;

use crate::glide::Glide;
use crate::style::color;
use detail::Rows;
use layout::MAX_COLUMNS;
use spark::{Draw, Sparks};

mod detail;
pub(crate) mod head;
mod layout;
mod spark;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_expand;
#[cfg(test)]
mod tests_refresh;
#[cfg(test)]
mod tests_why;

pub use detail::ROW_H;
pub use layout::*;

/// 0.0 folded .. 1.0 expanded, eased over `EXPAND_SECS` of wall-clock time. Reduced motion jumps.
pub fn openness(ctx: &egui::Context, id: CardId, expanded: bool, reduce_motion: bool) -> f32 {
    if reduce_motion {
        return f32::from(expanded);
    }
    ctx.animate_bool_with_time_and_easing(
        Id::unique(IdSalt::new(("expand", id))),
        expanded,
        EXPAND_SECS,
        easing::cubic_in_out,
    )
}

/// Which card has the keyboard and whether its ring is drawn (keyboard use, not mouse use).
#[derive(Debug, Clone, Copy, Default)]
pub struct Focus {
    pub id: Option<CardId>,
    pub ring: bool,
    /// Scroll the focused card into view this frame.
    pub reveal: bool,
}

#[derive(Default)]
struct CardState {
    scale: ScaleState,
    rows: Rows,
}

/// Per-card state (scale easing, remembered detail rows) and the chart buffers, reused across frames.
#[derive(Default)]
pub struct CardPainter {
    cards: HashMap<CardId, CardState>,
    sparks: Sparks,
    pub reduce_motion: bool,
}

impl CardPainter {
    /// Draws the cards and returns the one that was clicked, if any.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        models: &[CardModel],
        draw: (&History, &Palette, &Glide, Instant),
        focus: Focus,
    ) -> Option<CardId> {
        let (hist, pal, glide, now) = draw;
        let avail = ui.available_width();
        let cols = columns(avail);
        let w = column_width(avail, cols);
        let (grid, wide) = match models.split_last() {
            Some((last, rest)) if last.id == CardId::Why => (rest, Some(last)),
            _ => (models, None),
        };
        let mut clicked = None;
        for row in grid
            .chunks(cols)
            .chain(wide.into_iter().map(std::slice::from_ref))
        {
            let row_w = if row.len() == 1 && row[0].id == CardId::Why {
                avail
            } else {
                w
            };
            let mut heights = [0.0_f32; MAX_COLUMNS];
            let mut open = [0.0_f32; MAX_COLUMNS];
            for (i, m) in row.iter().enumerate() {
                let t = openness(ui.ctx(), m.id, m.expanded, self.reduce_motion);
                let st = self.cards.entry(m.id).or_default();
                st.rows.follow(m.expanded, &m.detail);
                if !m.expanded && t == 0.0 {
                    st.rows.rows.clear();
                }
                (open[i], heights[i]) = (t, open_height(m.chart.is_some(), st.rows.rows.len(), t));
            }
            let h = heights.iter().copied().fold(0.0, f32::max);
            let (strip, _) = ui.allocate_exact_size(egui::vec2(avail, h), Sense::hover());
            for (i, m) in row.iter().enumerate() {
                let min = Pos2::new(strip.left() + i as f32 * (row_w + GAP), strip.top());
                let card = Rect::from_min_size(min, egui::vec2(row_w, heights[i]));
                let resp = ui.interact(card, ui.make_persistent_id(("card", m.id)), Sense::CLICK);
                if resp.clicked() {
                    clicked = Some(m.id);
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let d = Draw {
                    hist,
                    pal,
                    ppp: ui.ctx().pixels_per_point(),
                    phase: glide.phase(now, m.expanded),
                };
                self.paint(ui, card, m, &d, (open[i], resp.hovered()));
                if focus.id == Some(m.id) {
                    if focus.ring {
                        let ring = Stroke::new(RING_W, color(pal.get(Token::Focus)));
                        ui.painter_at(card.expand(RING_W + 1.0)).rect_stroke(
                            card.expand(RING_W / 2.0),
                            CornerRadius::same(13),
                            ring,
                            StrokeKind::Middle,
                        );
                    }
                    if focus.reveal {
                        ui.scroll_to_rect(card.expand(GAP), None);
                    }
                }
            }
        }
        clicked
    }

    fn paint(&mut self, ui: &egui::Ui, rect: Rect, m: &CardModel, d: &Draw, state: (f32, bool)) {
        let (open, hovered) = state;
        let p = ui.painter_at(rect);
        let fill = if hovered {
            Token::CardHover
        } else {
            Token::Card
        };
        p.rect_filled(rect, CornerRadius::same(12), color(d.pal.get(fill)));
        let inner = rect.shrink(PAD);
        head::paint(&p, inner, m, d.pal);
        let st = self.cards.entry(m.id).or_default();
        let accent = color(d.pal.get(m.accent));
        let body_bottom = rect.top() + card_height(m.chart.is_some()) - PAD;
        if let Some(spec) = &m.chart {
            let chart = Rect::from_min_max(
                Pos2::new(inner.left(), body_bottom - CHART_H),
                Pos2::new(inner.right(), body_bottom),
            );
            self.sparks.paint(d, &p, chart, spec, &mut st.scale, accent);
        }
        if open > 0.0 {
            let area = Rect::from_min_size(
                Pos2::new(inner.left(), body_bottom + detail::DETAIL_GAP),
                egui::vec2(inner.width(), ROW_H),
            );
            st.rows.paint(&mut self.sparks, d, &p, area, open, accent);
        }
    }
}
