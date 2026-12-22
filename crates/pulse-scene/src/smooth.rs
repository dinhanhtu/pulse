//! Monotone cubic Hermite pieces: the smoothing that cannot overshoot the data (BH UI-002).
//!
//! Tangents are the harmonic mean of the neighbouring secants (Fritsch-Butland), zero at a
//! local extremum. That keeps every piece inside the range of its two end values, so a smooth
//! line never rises above the highest sample. All values are in "per piece" units: the spacing
//! between samples is 1, which is why no x coordinates appear here.

/// Tangent at a sample from the secants on its left and right (`None` at an end of a run).
pub fn tangent(left: Option<f32>, right: Option<f32>) -> f32 {
    match (left, right) {
        (Some(a), Some(b)) if a * b > 0.0 => 2.0 * a * b / (a + b),
        (Some(_), Some(_)) | (None, None) => 0.0,
        (Some(s), None) | (None, Some(s)) => s,
    }
}

/// Cubic Hermite value at `t` in 0..=1.
pub fn hermite(y0: f32, y1: f32, m0: f32, m1: f32, t: f32) -> f32 {
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0
        + (t3 - 2.0 * t2 + t) * m0
        + (-2.0 * t3 + 3.0 * t2) * y1
        + (t3 - t2) * m1
}

/// Straight pieces needed to stay within `tol` of the curve. The second derivative of a
/// Hermite piece is linear in `t`, so its larger end value bounds the chord error by `M / 8`
/// (per piece squared). `cap` is the budget the caller can afford.
pub fn pieces(y0: f32, y1: f32, m0: f32, m1: f32, tol: f32, cap: usize) -> usize {
    let d = y1 - y0;
    let bound = (6.0 * d - 4.0 * m0 - 2.0 * m1)
        .abs()
        .max((-6.0 * d + 2.0 * m0 + 4.0 * m1).abs());
    let want = (bound / (8.0 * tol)).sqrt().ceil();
    (want as usize).clamp(1, cap.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tangent_is_zero_at_extrema_and_the_secant_at_ends() {
        assert_eq!(tangent(Some(2.0), Some(-1.0)), 0.0);
        assert_eq!(tangent(Some(0.0), Some(3.0)), 0.0);
        assert_eq!(tangent(None, Some(4.0)), 4.0);
        assert_eq!(tangent(Some(4.0), None), 4.0);
        assert_eq!(tangent(Some(1.0), Some(3.0)), 1.5);
        assert_eq!(tangent(None, None), 0.0);
    }

    #[test]
    fn hermite_hits_its_end_points() {
        assert_eq!(hermite(3.0, 9.0, 1.0, 2.0, 0.0), 3.0);
        assert!((hermite(3.0, 9.0, 1.0, 2.0, 1.0) - 9.0).abs() < 1e-5);
    }

    #[test]
    fn steep_steps_never_overshoot_either_end() {
        // A step from 0 to 100 next to flat neighbours is the classic overshoot case.
        let ys = [0.0f32, 0.0, 100.0, 100.0];
        let sec: Vec<f32> = ys.windows(2).map(|w| w[1] - w[0]).collect();
        let m1 = tangent(Some(sec[0]), Some(sec[1]));
        let m2 = tangent(Some(sec[1]), Some(sec[2]));
        for q in 0..=100 {
            let y = hermite(0.0, 100.0, m1, m2, q as f32 / 100.0);
            assert!((0.0..=100.0).contains(&y), "t={q}: {y}");
        }
    }

    #[test]
    fn piece_count_respects_tolerance_and_cap() {
        assert_eq!(pieces(5.0, 5.0, 0.0, 0.0, 0.25, 8), 1);
        let curved = pieces(0.0, 10.0, 0.0, 0.0, 0.25, 64);
        assert!(curved > 1 && curved < 64, "{curved}");
        assert_eq!(pieces(0.0, 1000.0, 0.0, 0.0, 0.25, 4), 4);
        assert_eq!(pieces(0.0, 1000.0, 0.0, 0.0, 0.25, 0), 1);
    }
}
