//! The rows shown inside an expanded card: label, a small sparkline when the row has a series,
//! and the value. The sparkline takes whatever room label and value leave; with less than
//! `MIN_SPARK_W` it is left out rather than squeezed.

use eframe::egui::text::LayoutJob;
use eframe::egui::{Color32, FontId, Painter, Pos2, Rect, vec2};
use pulse_scene::model::DetailRow;
use pulse_scene::scale::ScaleState;

use super::spark::{Draw, Sparks};
use crate::style::color;

pub const ROW_H: f32 = 22.0;
/// Space between the card's chart and its first detail row.
pub const DETAIL_GAP: f32 = 10.0;
const MIN_SPARK_W: f32 = 24.0;
const SPARK_H: f32 = 14.0;
const TEXT_SIZE: f32 = 12.5;
const COL_GAP: f32 = 10.0;

/// Height of the fully open detail block (zero when there is nothing to show).
pub fn height(rows: usize) -> f32 {
    if rows == 0 {
        0.0
    } else {
        DETAIL_GAP + rows as f32 * ROW_H
    }
}

/// What a card remembers between frames so it can close smoothly after its model has dropped
/// the rows.
#[derive(Default)]
pub struct Rows {
    pub rows: Vec<DetailRow>,
    scales: Vec<ScaleState>,
}

impl Rows {
    /// Keeps the rows of an open card; a closing card keeps showing the last ones.
    pub fn follow(&mut self, open: bool, model_rows: &[DetailRow]) {
        if open && self.rows != model_rows {
            self.rows.clear();
            self.rows.extend_from_slice(model_rows);
        }
    }

    /// `area` is the fully open block; `fade` is the card's openness, so rows appear and vanish with the height.
    pub fn paint(
        &mut self,
        sparks: &mut Sparks,
        d: &Draw,
        p: &Painter,
        area: Rect,
        fade: f32,
        accent: Color32,
    ) {
        self.scales
            .resize_with(self.rows.len(), ScaleState::default);
        let (text, dim) = (
            color(d.pal.text).gamma_multiply(fade),
            color(d.pal.text_dim).gamma_multiply(fade),
        );
        let font = FontId::proportional(TEXT_SIZE);
        for (i, (row, scale)) in self.rows.iter().zip(&mut self.scales).enumerate() {
            let r = Rect::from_min_size(
                area.min + vec2(0.0, i as f32 * ROW_H),
                vec2(area.width(), ROW_H),
            );
            if r.top() > p.clip_rect().bottom() {
                break;
            }
            if row.value.is_empty() {
                // A note: the label is a sentence, so it gets the whole row and an ellipsis.
                let mut job = LayoutJob::simple(row.label.clone(), font.clone(), dim, r.width());
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                let g = p.layout_job(job);
                p.galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, dim);
                continue;
            }
            let label = p.layout_no_wrap(row.label.clone(), font.clone(), dim);
            let tone = row
                .tone
                .map_or(text, |t| color(d.pal.get(t)).gamma_multiply(fade));
            let value = p.layout_no_wrap(row.value.clone(), font.clone(), tone);
            let (lw, vw) = (label.size().x, value.size().x);
            p.galley(
                Pos2::new(r.left(), r.center().y - label.size().y / 2.0),
                label,
                dim,
            );
            p.galley(
                Pos2::new(r.right() - vw, r.center().y - value.size().y / 2.0),
                value,
                tone,
            );
            let spark = Rect::from_min_max(
                Pos2::new(r.left() + lw + COL_GAP, r.center().y - SPARK_H / 2.0),
                Pos2::new(r.right() - vw - COL_GAP, r.center().y + SPARK_H / 2.0),
            );
            if let Some(spec) = row.chart.as_ref().filter(|_| spark.width() >= MIN_SPARK_W) {
                sparks.paint(d, p, spark, spec, scale, accent.gamma_multiply(fade));
            }
        }
    }
}
