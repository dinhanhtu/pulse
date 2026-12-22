//! Eased maximum for rate charts (FR-011): the scale follows the data but never lurches.

/// Below this a chart would zoom into noise; 1 KiB/s reads as "idle".
pub const FLOOR: f32 = 1024.0;
/// One frame never moves the scale by more than this factor, up or down.
const MAX_GROWTH: f32 = 1.25;
const SHRINK_STEP: f32 = 0.98;
/// The scale only starts to fall once the data needs less than this share of it, so a peak
/// that is merely a little lower than before does not make the chart breathe.
const SHRINK_BAND: f32 = 0.8;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScaleState {
    max: f32,
}

impl ScaleState {
    pub fn max(&self) -> f32 {
        self.max
    }

    /// One frame: moves the eased maximum toward `nice_ceiling(data_max)` and returns it.
    /// Growth is immediate up to the per-frame cap; shrinking is a slow decay with hysteresis.
    pub fn update(&mut self, data_max: f32) -> f32 {
        let target = nice_ceiling(data_max);
        if self.max <= 0.0 {
            self.max = target;
        } else if target > self.max {
            self.max = target.min(self.max * MAX_GROWTH);
        } else if target < self.max * SHRINK_BAND {
            self.max = target.max(self.max * SHRINK_STEP);
        }
        self.max
    }
}

/// The next 1-2-5 step at or above `v`, never below [`FLOOR`].
pub fn nice_ceiling(v: f32) -> f32 {
    let v = if v.is_finite() { v.max(FLOOR) } else { FLOOR };
    let decade = 10f32.powf(v.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .iter()
        .map(|m| m * decade)
        .find(|c| *c >= v * 0.999_999)
        .unwrap_or(10.0 * decade)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ceilings_follow_the_one_two_five_ladder_with_a_floor() {
        assert_eq!(nice_ceiling(0.0), 2000.0);
        assert_eq!(nice_ceiling(f32::NAN), 2000.0);
        assert_eq!(nice_ceiling(2001.0), 5000.0);
        assert_eq!(nice_ceiling(5000.0), 5000.0);
        assert_eq!(nice_ceiling(7.0e6), 1.0e7);
    }

    #[test]
    fn first_frame_takes_the_target_and_growth_is_capped_per_frame() {
        let mut s = ScaleState::default();
        assert_eq!(s.update(0.0), 2000.0);
        let mut prev = s.max();
        for _ in 0..80 {
            let m = s.update(1.0e9);
            assert!(m <= prev * 1.25 + 0.01, "{prev} -> {m}");
            prev = m;
        }
        assert_eq!(prev, 1.0e9);
    }

    #[test]
    fn shrinking_is_slow_and_has_a_dead_band() {
        let mut s = ScaleState::default();
        s.update(1.0e6);
        // 0.85 of the scale is still inside the band: nothing moves.
        assert_eq!(s.update(0.85e6), 1.0e6);
        assert!((s.update(5.0e5) - 0.98e6).abs() < 1.0);
        let mut prev = s.max();
        for _ in 0..500 {
            let m = s.update(0.0);
            assert!(m >= prev * 0.98 - 0.01 && m <= prev, "{prev} -> {m}");
            prev = m;
        }
        assert!(
            (2000.0..=2500.0).contains(&prev),
            "settles inside the band: {prev}"
        );
    }

    #[test]
    fn no_frame_jumps_more_than_a_quarter_on_noisy_input() {
        let (mut s, mut prev, mut x) = (ScaleState::default(), 0.0f32, 12345u32);
        for _ in 0..2000 {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let m = s.update((x >> 8) as f32 % 3.0e6);
            if prev > 0.0 {
                assert!(
                    (0.98 - 1e-4..=1.25 + 1e-4).contains(&(m / prev)),
                    "{prev} -> {m}"
                );
            }
            prev = m;
        }
    }
}
