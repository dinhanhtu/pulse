//! UI-004 / UI-006 (TC-012): expand and collapse are eased over about 300 ms of wall-clock time,
//! instant with reduced motion, and an open card lists its detail rows.

use std::time::Instant;

use eframe::egui::{self, Shape};
use pulse_core::fold::{CardId, FoldState, ThemeChoice};
use pulse_core::theme::palette;
use pulse_core::{History, Snapshot};
use pulse_scene::cards::cards;
use pulse_scene::model::CardModel;

use super::tests::snapshot;
use super::*;

fn scene(expanded: bool) -> (Vec<CardModel>, History) {
    let mut h = History::new(300);
    let mut last = Snapshot::default();
    for i in 0..40 {
        last = snapshot(i);
        h.push_cycle(&last, false);
    }
    let mut fold = FoldState::default();
    if expanded {
        fold.toggle_card(CardId::Cpu);
    }
    (cards(&last, &h, &fold), h)
}

/// A context that runs frames at chosen wall-clock times.
pub(super) struct Rig {
    ctx: egui::Context,
    painter: CardPainter,
    pub(super) h: History,
}

impl Rig {
    pub(super) fn new(reduce_motion: bool) -> Self {
        let ctx = egui::Context::default();
        crate::style::apply(&ctx, ThemeChoice::Dark);
        let painter = CardPainter {
            reduce_motion,
            ..Default::default()
        };
        Self {
            ctx,
            painter,
            h: scene(false).1,
        }
    }

    /// Runs one frame at time `t` seconds and returns the shapes.
    pub(super) fn frame(&mut self, t: f64, models: &[CardModel]) -> Vec<Shape> {
        let input = egui::RawInput {
            time: Some(t),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(420.0, 900.0),
            )),
            ..Default::default()
        };
        let (h, pal, glide) = (&self.h, palette(ThemeChoice::Dark), Glide::new(true));
        let painter = &mut self.painter;
        let out = self.ctx.run_ui(input, |ui| {
            painter.show(
                ui,
                models,
                (h, pal, &glide, Instant::now()),
                Focus::default(),
            );
        });
        let shapes = out.shapes.iter().map(|c| c.shape.clone()).collect();
        out.drop_without_applying_deltas();
        shapes
    }
}

fn card_heights(shapes: &[Shape]) -> Vec<f32> {
    shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Rect(r) => Some(r.rect.height()),
            _ => None,
        })
        .collect()
}

pub(super) fn texts(shapes: &[Shape]) -> Vec<String> {
    shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Text(t) => Some(t.galley.text().to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn rows_add_height_only_in_proportion_to_openness() {
    let base = card_height(true);
    assert_eq!(open_height(true, 4, 0.0), base);
    assert_eq!(open_height(true, 0, 1.0), base, "no rows, nothing to open");
    let full = open_height(true, 4, 1.0);
    assert!((full - base - (detail::DETAIL_GAP + 4.0 * ROW_H)).abs() < 1e-4);
    assert!(open_height(true, 4, 0.5) > base && open_height(true, 4, 0.5) < full);
}

// UI-004: about 300 ms, eased, wall-clock.
#[test]
fn openness_follows_a_300ms_eased_curve_in_wall_clock_time() {
    let ctx = egui::Context::default();
    let at = |t: f64, target: bool| {
        let input = egui::RawInput {
            time: Some(t),
            ..Default::default()
        };
        let mut v = 0.0;
        ctx.run_ui(input, |_| v = openness(&ctx, CardId::Cpu, target, false))
            .drop_without_applying_deltas();
        v
    };
    let frame = |k: u32| 20.0 + f64::from(k) / 60.0;
    assert_eq!(at(frame(0), false), 0.0);
    let curve: Vec<f32> = (1..=24).map(|k| at(frame(k), true)).collect();
    assert!(
        curve.windows(2).all(|w| w[0] <= w[1]),
        "never goes back: {curve:?}"
    );
    assert!(curve[2] < 0.05, "slow start (ease-in): {}", curve[2]);
    assert!(
        (curve[8] - 0.5).abs() < 0.05,
        "half way after 150 ms: {}",
        curve[8]
    );
    assert!(
        curve[15] > 0.9 && curve[15] < 1.0,
        "still easing out at 267 ms"
    );
    assert_eq!(curve[19], 1.0, "done after 300 ms at 60 Hz");
}

#[test]
fn reduced_motion_is_instant_both_ways() {
    let ctx = egui::Context::default();
    assert_eq!(openness(&ctx, CardId::Cpu, true, true), 1.0);
    assert_eq!(openness(&ctx, CardId::Cpu, false, true), 0.0);
}

#[test]
fn an_open_card_lists_its_rows_and_grows_to_fit_them() {
    let mut rig = Rig::new(true);
    let (open, _) = scene(true);
    let cpu_rows = open[0].detail.len();
    assert!(cpu_rows >= 4);
    let shapes = rig.frame(1.0, &open);
    let t = texts(&shapes);
    assert!((0..4).all(|i| t.contains(&format!("Core {i}"))), "{t:?}");
    let want = open_height(true, cpu_rows, 1.0);
    assert!(card_heights(&shapes).iter().any(|h| (h - want).abs() < 0.5));
}

// The model drops the rows when the card folds; the card still has to shrink smoothly.
#[test]
fn a_closing_card_keeps_its_rows_until_it_is_shut() {
    let mut rig = Rig::new(false);
    let (open, _) = scene(true);
    let (shut, _) = scene(false);
    rig.frame(5.0, &shut);
    rig.frame(5.1, &open);
    let full = rig.frame(6.0, &open);
    assert!(texts(&full).contains(&"Core 0".to_string()));
    rig.frame(6.1, &shut);
    let mid = rig.frame(6.25, &shut);
    assert!(texts(&mid).contains(&"Core 0".to_string()), "still closing");
    let h = card_heights(&mid)[0];
    assert!(h > card_height(true) && h < open_height(true, open[0].detail.len(), 1.0));
    let done = rig.frame(6.6, &shut);
    assert!(!texts(&done).contains(&"Core 0".to_string()));
    assert_eq!(card_heights(&done)[0], card_height(true));
}
