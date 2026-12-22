use std::time::{Duration, Instant};

use super::*;

const MS: fn(u64) -> Duration = Duration::from_millis;

fn glide_after_sample() -> (Glide, Instant) {
    let t0 = Instant::now();
    let mut g = Glide::new(false);
    g.on_sample(t0);
    (g, t0)
}

// TC-013 / ladder step c: a folded sparkline steps once per sample and asks for no frames.
#[test]
fn folded_charts_never_animate_or_request_frames() {
    let (g, t0) = glide_after_sample();
    for dt in [0, 100, 349, 500] {
        assert_eq!(g.phase(t0 + MS(dt), false), 0.0);
    }
    assert_eq!(g.repaint_after(t0 + MS(10), false), None);
}

#[test]
fn expanded_chart_eases_from_zero_to_just_under_one() {
    let (g, t0) = glide_after_sample();
    assert_eq!(g.phase(t0, true), 0.0);
    let mid = g.phase(t0 + MS(175), true);
    assert!(
        mid > 0.5 && mid < 1.0,
        "ease-out is past halfway at half time: {mid}"
    );
    let end = g.phase(t0 + SLIDE, true);
    assert!(end > 0.99 && end < 1.0, "CT-002 requires phase < 1: {end}");
    assert_eq!(g.phase(t0 + MS(900), true), end);
    let mut prev = 0.0;
    for dt in (0..=350).step_by(10) {
        let p = g.phase(t0 + MS(dt), true);
        assert!(p >= prev, "monotonic at {dt} ms");
        prev = p;
    }
}

#[test]
fn frames_are_requested_only_while_sliding() {
    let (g, t0) = glide_after_sample();
    assert_eq!(g.repaint_after(t0 + MS(100), true), Some(Duration::ZERO));
    assert_eq!(g.repaint_after(t0 + SLIDE, true), None);
    assert_eq!(
        Glide::new(false).repaint_after(t0, true),
        None,
        "no sample yet, nothing to slide"
    );
}

#[test]
fn a_new_sample_restarts_the_slide() {
    let (mut g, t0) = glide_after_sample();
    let later = t0 + MS(1000);
    assert!(g.phase(later, true) > 0.99);
    g.on_sample(later);
    assert_eq!(g.phase(later, true), 0.0);
    assert!(g.repaint_after(later, true).is_some());
}

// --reduce-motion: the chart steps, it does not glide.
#[test]
fn reduce_motion_means_no_slide() {
    let t0 = Instant::now();
    let mut g = Glide::new(true);
    g.on_sample(t0);
    assert_eq!(g.phase(t0 + MS(100), true), 0.0);
    assert_eq!(g.repaint_after(t0 + MS(100), true), None);
}
