use pulse_scene::Rgba;
use pulse_scene::geometry::ChartGeometry;

use super::render;
use crate::graphics::PixelBuf;

const ACCENT: Rgba = Rgba(90, 170, 255, 255);
const CARD: Rgba = Rgba(28, 32, 39, 255);
const W: u32 = 64;
const H: u32 = 40;

fn line_at(y: f32) -> ChartGeometry {
    ChartGeometry {
        outline: vec![[0.0, y], [32.0, y], [64.0, y]],
        baseline_y: H as f32,
        segments: std::iter::once(0..3).collect(),
        scale_max: 1.0,
    }
}

fn px(b: &PixelBuf, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * b.w + x) * 4) as usize;
    b.rgba[i..i + 4].try_into().unwrap()
}

fn card() -> [u8; 4] {
    [CARD.0, CARD.1, CARD.2, 255]
}

fn dist(p: [u8; 4], q: [u8; 4]) -> i32 {
    (0..3)
        .map(|c| (i32::from(p[c]) - i32::from(q[c])).abs())
        .sum()
}

#[test]
fn the_buffer_has_the_requested_size_and_is_fully_opaque() {
    let b = render(&line_at(20.0), W, H, ACCENT, CARD);
    assert_eq!((b.w, b.h), (W, H));
    assert_eq!(b.rgba.len(), (W * H * 4) as usize);
    assert!(b.rgba.chunks(4).all(|p| p[3] == 255));
}

#[test]
fn an_empty_chart_is_exactly_the_card_colour() {
    let b = render(&ChartGeometry::default(), W, H, ACCENT, CARD);
    assert!(b.rgba.chunks(4).all(|p| p == card()));
}

#[test]
fn the_stroke_centre_is_the_accent_colour() {
    let b = render(&line_at(20.0), W, H, ACCENT, CARD);
    assert_eq!(px(&b, 32, 20), [90, 170, 255, 255]);
    assert_eq!(px(&b, 32, 19), [90, 170, 255, 255]);
}

#[test]
fn a_half_covered_edge_pixel_is_between_the_accent_and_the_card() {
    let b = render(&line_at(20.5), W, H, ACCENT, CARD);
    let p = px(&b, 32, 19);
    for c in 0..3 {
        let (lo, hi) = (CARD_ARR[c].min(ACC_ARR[c]), CARD_ARR[c].max(ACC_ARR[c]));
        assert!(p[c] > lo && p[c] < hi, "channel {c}: {p:?}");
    }
}

const CARD_ARR: [u8; 3] = [28, 32, 39];
const ACC_ARR: [u8; 3] = [90, 170, 255];

#[test]
fn the_fill_fades_from_the_line_down_to_the_baseline() {
    let b = render(&line_at(10.0), W, H, ACCENT, CARD);
    let (near, far) = (px(&b, 32, 14), px(&b, 32, 38));
    assert!(
        dist(near, card()) > dist(far, card()),
        "{near:?} vs {far:?}"
    );
    assert!(dist(far, card()) > 0, "the fade reaches the bottom edge");
    assert!(dist(near, [90, 170, 255, 255]) > 0, "not a solid block");
}

#[test]
fn a_gap_between_segments_draws_nothing() {
    let g = ChartGeometry {
        outline: vec![
            [0.0, 20.0],
            [10.0, 20.0],
            [20.0, 20.0],
            [50.0, 20.0],
            [60.0, 20.0],
            [63.0, 20.0],
        ],
        baseline_y: H as f32,
        segments: vec![0..3, 3..6],
        scale_max: 1.0,
    };
    let b = render(&g, W, H, ACCENT, CARD);
    assert_eq!(px(&b, 35, 20), card());
    assert_eq!(px(&b, 35, 30), card());
    assert_eq!(px(&b, 5, 20), [90, 170, 255, 255]);
}

#[test]
fn a_lone_point_draws_nothing_and_does_not_panic() {
    let g = ChartGeometry {
        outline: vec![[10.0, 20.0]],
        baseline_y: H as f32,
        segments: std::iter::once(0..1).collect(),
        scale_max: 1.0,
    };
    let b = render(&g, W, H, ACCENT, CARD);
    assert!(b.rgba.chunks(4).all(|p| p == card()));
}
