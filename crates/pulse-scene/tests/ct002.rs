//! CT-002 contract: golden geometry, no overshoot, gap split, determinism, point budget.

use pulse_core::SeriesId;
use pulse_scene::geometry::{ChartGeometry, chart_geometry, chart_geometry_into};
use pulse_scene::scale::ScaleState;
use pulse_scene::smooth::{hermite, tangent};

mod common;
use common::*;

#[test]
fn golden_five_samples_peak_in_the_middle() {
    let h = history(5, &some(&[0.0, 50.0, 100.0, 50.0, 0.0]));
    let g = geo(&h, (40.0, 20.0), 0.0);
    assert_eq!(g.baseline_y, 20.0);
    assert_eq!(g.scale_max, 100.0);
    assert_eq!(g.segments, vec![0..g.outline.len()]);
    let at = |x: f32| g.outline.iter().find(|p| (p[0] - x).abs() < 1e-4).copied();
    assert_eq!(at(0.0), Some([0.0, 20.0]));
    assert_eq!(at(10.0), Some([10.0, 10.0]));
    assert_eq!(at(20.0), Some([20.0, 0.0]));
    assert_eq!(at(40.0), Some([40.0, 20.0]));
}

#[test]
fn output_is_deterministic_and_the_buffer_variant_matches() {
    let vals: Vec<f32> = (0..CAP).map(|i| (i * 37 % 100) as f32).collect();
    let h = history(CAP, &some(&vals));
    let (mut a, mut b) = (ScaleState::default(), ScaleState::default());
    let one = chart_geometry(&spec(), &h, (600.0, 80.0), 0.3, &mut a);
    let mut two = ChartGeometry::default();
    chart_geometry_into(&spec(), &h, (600.0, 80.0), 0.3, &mut b, &mut two);
    assert_eq!(one, two);
    let again = chart_geometry(&spec(), &h, (600.0, 80.0), 0.3, &mut ScaleState::default());
    assert_eq!(one, again);
}

#[test]
fn the_outline_never_leaves_the_data_range() {
    let mut x = 7u32;
    let vals: Vec<f32> = (0..CAP)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            20.0 + (x >> 24) as f32 / 255.0 * 60.0
        })
        .collect();
    let (lo, hi) = vals
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    for phase in [0.0, 0.5] {
        let g = geo(&history(CAP, &some(&vals)), (600.0, 100.0), phase);
        let top = 100.0 - hi; // pixel y of the data maximum at h = 100
        let bottom = 100.0 - lo;
        assert!(
            g.outline
                .iter()
                .all(|p| p[1] >= top - 1e-3 && p[1] <= bottom + 1e-3),
            "phase {phase}"
        );
    }
}

#[test]
fn a_gap_splits_the_outline_and_the_ring_keeps_the_newest_300() {
    // TC-007: 305 samples, then a suspended gap: length 300, the gap is a None entry.
    let mut vals = some(&(0..305).map(|i| (i % 90) as f32).collect::<Vec<_>>());
    vals.push(None);
    vals.extend(some(&[10.0, 20.0, 30.0]));
    let h = history(CAP, &vals);
    assert_eq!(h.series(&SeriesId::CpuTotal).len(), CAP);
    let g = geo(&h, (600.0, 60.0), 0.0);
    assert_eq!(g.segments.len(), 2, "{:?}", g.segments);
    assert_eq!(g.segments[0].end, g.segments[1].start);
    let (a, b) = (&g.segments[0], &g.segments[1]);
    assert!(g.outline[a.end - 1][0] < g.outline[b.start][0]);
    assert!(
        g.outline[b.start][0] > 590.0,
        "the three newest samples sit at the right edge"
    );
}

#[test]
fn point_budget_is_two_per_pixel_for_every_width() {
    let vals: Vec<f32> = (0..CAP)
        .map(|i| 50.0 + 45.0 * ((i as f32) * 0.9).sin())
        .collect();
    let h = history(CAP, &some(&vals));
    for w in [50.0f32, 100.0, 299.0, 300.0, 601.0, 1200.0, 2400.0] {
        for phase in [0.0, 0.7] {
            let g = geo(&h, (w, 40.0), phase);
            assert!(
                g.outline.len() as f32 <= w * 2.0,
                "w={w} phase={phase}: {}",
                g.outline.len()
            );
            assert!(
                g.outline.windows(2).all(|p| p[1][0] >= p[0][0]),
                "x runs left to right"
            );
            assert!(g.outline.iter().all(|p| (0.0..=w).contains(&p[0])));
        }
    }
}

#[test]
fn flattening_stays_within_a_quarter_pixel_of_the_curve() {
    let vals: Vec<f32> = (0..CAP)
        .map(|i| 50.0 + 40.0 * ((i as f32) / 9.0).sin())
        .collect();
    let (w, h) = (600.0f32, 100.0f32);
    let g = geo(&history(CAP, &some(&vals)), (w, h), 0.0);
    let step = w / (CAP - 1) as f32;
    let y = |i: usize| h - vals[i];
    let sec = |i: usize| y(i + 1) - y(i);
    let m = |i: usize| tangent((i > 0).then(|| sec(i - 1)), (i + 1 < CAP).then(|| sec(i)));
    let mut worst = 0.0f32;
    for pair in g.outline.windows(2) {
        let xm = (pair[0][0] + pair[1][0]) / 2.0;
        let i = ((xm / step) as usize).min(CAP - 2);
        let t = xm / step - i as f32;
        let want = hermite(y(i), y(i + 1), m(i), m(i + 1), t);
        let got = (pair[0][1] + pair[1][1]) / 2.0;
        worst = worst.max((got - want).abs());
    }
    assert!(worst <= 0.25 + 1e-3, "worst chord error {worst}");
}
