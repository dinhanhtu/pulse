use std::time::Instant;

use eframe::egui::{self, Shape};
use pulse_core::fold::ThemeChoice;
use pulse_core::theme::{DARK, LIGHT};
use pulse_core::{CoreSample, CpuSample, History, MemSample, Snapshot};
use pulse_scene::cards::cards;

use super::*;
use crate::glide::Glide;
use crate::style::color;

pub(super) fn snapshot(i: usize) -> Snapshot {
    let wave = ((i as f32) * 0.3).sin() * 20.0 + 40.0;
    Snapshot {
        seq: i as u64 + 1,
        cpu: CpuSample {
            total_pct: wave,
            per_core: vec![CoreSample::default(); 4],
            fresh: i > 0,
        },
        mem: MemSample {
            total: 8 << 30,
            used: (3 << 30) + (i as u64) * (1 << 20),
            available: 4 << 30,
            ..Default::default()
        },
        ..Snapshot::default()
    }
}

fn scene(n: usize) -> (Vec<pulse_scene::model::CardModel>, History) {
    let mut h = History::new(300);
    let mut last = Snapshot::default();
    for i in 0..n {
        last = snapshot(i);
        h.push_cycle(&last, false);
    }
    (cards(&last, &h, &Default::default()), h)
}

fn frame(
    models: &[pulse_scene::model::CardModel],
    h: &History,
    w: f32,
    theme: ThemeChoice,
) -> Vec<Shape> {
    let ctx = egui::Context::default();
    crate::style::apply(&ctx, theme);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(w, 800.0),
        )),
        ..Default::default()
    };
    let mut painter = CardPainter::default();
    let pal = pulse_core::theme::palette(theme);
    let glide = Glide::new(false);
    let mut run = |ui: &mut egui::Ui| {
        let draw = (h, pal, &glide, Instant::now());
        painter.show(ui, models, draw, Focus::default());
    };
    for _ in 0..2 {
        ctx.run_ui(input.clone(), &mut run)
            .drop_without_applying_deltas();
    }
    let out = ctx.run_ui(input, &mut run);
    let shapes = out.shapes.iter().map(|c| c.shape.clone()).collect();
    out.drop_without_applying_deltas();
    shapes
}

#[test]
fn columns_grow_with_width_and_always_fit() {
    assert_eq!(columns(280.0), 1);
    assert_eq!(columns(620.0), 2);
    assert_eq!(columns(940.0), 3);
    assert_eq!(columns(4000.0), 3);
    for w in [200.0_f32, 320.0, 700.0, 1280.0] {
        let c = columns(w);
        let total = column_width(w, c) * c as f32 + GAP * (c - 1) as f32;
        assert!((total - w).abs() < 0.01, "{w}: {total}");
    }
}

#[test]
fn a_card_without_a_chart_is_shorter() {
    assert!(card_height(true) > card_height(false) + CHART_H - 1.0);
}

#[test]
fn long_values_shrink_to_fit_but_not_below_the_floor() {
    assert_eq!(fit_size(100.0, 26.0, 200.0), 26.0);
    let s = fit_size(400.0, 26.0, 200.0);
    assert!((s - 13.0).abs() < 0.01 || s == MIN_VALUE, "{s}");
    assert_eq!(fit_size(4000.0, 26.0, 200.0), MIN_VALUE);
}

// TC-001 / UI-001: one filled card per model, each with its own soft chart.
#[test]
fn every_card_gets_a_surface_and_a_chart_mesh() {
    let (models, h) = scene(40);
    assert_eq!(models.len(), 3, "cpu, memory and the Why card");
    let shapes = frame(&models, &h, 420.0, ThemeChoice::Dark);
    let rects = shapes
        .iter()
        .filter(|s| matches!(s, Shape::Rect(_)))
        .count();
    let meshes = shapes
        .iter()
        .filter(|s| matches!(s, Shape::Mesh(_)))
        .count();
    assert_eq!(rects, 3);
    assert_eq!(meshes, 2, "the Why card has no chart");
}

// UI-002: soft area charts only, no grid, ticks or axis lines.
#[test]
fn no_lines_grid_or_ticks_are_drawn() {
    let (models, h) = scene(40);
    let shapes = frame(&models, &h, 420.0, ThemeChoice::Dark);
    let lines = shapes
        .iter()
        .filter(|s| {
            matches!(
                s,
                Shape::LineSegment { .. } | Shape::Path(_) | Shape::Vec(_)
            )
        })
        .count();
    assert_eq!(lines, 0);
}

// UI-002 / UI-012: every colour is a palette token of the active theme.
#[test]
fn colours_come_from_the_palette() {
    for (theme, p) in [(ThemeChoice::Dark, DARK), (ThemeChoice::Light, LIGHT)] {
        let (models, h) = scene(40);
        let accents = [p.accent_cpu, p.accent_mem].map(color);
        for s in frame(&models, &h, 420.0, theme) {
            match s {
                Shape::Rect(r) => assert_eq!(r.fill, color(p.card)),
                Shape::Mesh(m) => {
                    let [r, g, b, _] = m.vertices[0].color.to_srgba_unmultiplied();
                    let near = |a: egui::Color32| {
                        (i32::from(a.r()) - i32::from(r)).abs() <= 3
                            && (i32::from(a.g()) - i32::from(g)).abs() <= 3
                            && (i32::from(a.b()) - i32::from(b)).abs() <= 3
                    };
                    assert!(accents.iter().any(|a| near(*a)), "{theme:?}: {r},{g},{b}");
                }
                _ => {}
            }
        }
    }
}

#[test]
fn no_models_draws_nothing() {
    let h = History::new(300);
    let shapes = frame(&[], &h, 420.0, ThemeChoice::Dark);
    assert!(
        shapes
            .iter()
            .all(|s| !matches!(s, Shape::Mesh(_) | Shape::Rect(_)))
    );
}
