//! CT-002 contract, part 2: scrolling, empty history, rate scale easing, time budget.

use std::time::Instant;

use pulse_core::{History, SeriesId, Snapshot};
use pulse_scene::geometry::{ChartGeometry, chart_geometry_into};
use pulse_scene::model::{ChartSpec, ScaleMode};
use pulse_scene::scale::ScaleState;

mod common;
use common::*;

#[test]
fn scrolling_moves_the_chart_left_and_keeps_the_edge_filled() {
    let h = history(
        10,
        &some(&[10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 95.0]),
    );
    let (a, b) = (geo(&h, (90.0, 50.0), 0.0), geo(&h, (90.0, 50.0), 0.5));
    assert_eq!(a.outline.last().unwrap()[0], 90.0);
    assert_eq!(
        b.outline.last().unwrap()[0],
        90.0,
        "hold tail reaches the edge"
    );
    assert_eq!(a.outline[0][0], 0.0);
    // Half a step (5 px) to the left: the same sample now sits 5 px earlier.
    let y_at = |g: &ChartGeometry, x: f32| {
        g.outline
            .iter()
            .find(|p| (p[0] - x).abs() < 1e-3)
            .map(|p| p[1])
    };
    assert_eq!(y_at(&a, 80.0), y_at(&b, 75.0));
}

#[test]
fn empty_history_and_unknown_series_give_an_empty_outline() {
    let g = geo(&History::new(CAP), (100.0, 40.0), 0.0);
    assert!(g.outline.is_empty() && g.segments.is_empty());
    assert_eq!(g.baseline_y, 40.0);
}

#[test]
fn rate_scale_eases_instead_of_jumping() {
    let mut vals = vec![1000.0f32; 20];
    vals.extend([5.0e7; 5]);
    let h = {
        let mut h = History::new(CAP);
        for (i, v) in vals.iter().enumerate() {
            let snap = Snapshot {
                seq: i as u64 + 1,
                nets: vec![pulse_core::NetSample {
                    iface: "e".into(),
                    rx_bps: f64::from(*v),
                    up: true,
                    fresh: true,
                    ..Default::default()
                }],
                ..Snapshot::default()
            };
            h.push_cycle(&snap, false);
        }
        h
    };
    let spec = ChartSpec {
        series: SeriesId::NetRx("e".into()),
        scale: ScaleMode::AutoRate,
    };
    let mut st = ScaleState::default();
    let mut prev = 0.0f32;
    let mut g = ChartGeometry::default();
    for _ in 0..8 {
        chart_geometry_into(&spec, &h, (300.0, 50.0), 0.0, &mut st, &mut g);
        assert!(
            prev == 0.0 || g.scale_max <= prev * 1.25 + 0.01,
            "{prev} -> {}",
            g.scale_max
        );
        assert!(
            g.outline.iter().all(|p| (0.0..=50.0).contains(&p[1])),
            "clamped to the chart box"
        );
        prev = g.scale_max;
    }
}

#[test]
fn geometry_budget_300_samples_at_600_px() {
    let vals: Vec<f32> = (0..CAP)
        .map(|i| 50.0 + 40.0 * ((i as f32) / 7.0).sin())
        .collect();
    let h = history(CAP, &some(&vals));
    let (mut st, mut g) = (ScaleState::default(), ChartGeometry::default());
    chart_geometry_into(&spec(), &h, (600.0, 100.0), 0.2, &mut st, &mut g);
    let ptr = g.outline.as_ptr();
    let t = Instant::now();
    for _ in 0..200 {
        chart_geometry_into(&spec(), &h, (600.0, 100.0), 0.2, &mut st, &mut g);
    }
    let us = t.elapsed().as_secs_f64() * 1e6 / 200.0;
    eprintln!(
        "chart_geometry_into: {us:.1} us per call, {} points",
        g.outline.len()
    );
    assert_eq!(ptr, g.outline.as_ptr(), "no reallocation after warm-up");
    // The 100 us target is for an optimised build; a debug build only has to be sane.
    assert!(
        us < if cfg!(debug_assertions) {
            3000.0
        } else {
            100.0
        }
    );
}
