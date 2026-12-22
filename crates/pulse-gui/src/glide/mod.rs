//! Sample-slide easing (ladder step c, decision in plan.md): the newest point glides in over
//! 350 ms, and only for charts that are visible and expanded. Folded sparklines step once per
//! sample and ask for no frames of their own, which is what keeps idle CPU under the limit.

use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

pub const SLIDE: Duration = Duration::from_millis(350);
/// CT-002: `phase` is in `0..1`, so the eased value stops just short of 1.
const MAX_PHASE: f32 = 0.999;

#[derive(Debug, Clone, Copy)]
pub struct Glide {
    started: Option<Instant>,
    reduce_motion: bool,
}

impl Glide {
    pub fn new(reduce_motion: bool) -> Self {
        Self {
            started: None,
            reduce_motion,
        }
    }

    pub fn on_sample(&mut self, now: Instant) {
        self.started = Some(now);
    }

    fn progress(&self, now: Instant) -> Option<f32> {
        if self.reduce_motion {
            return None;
        }
        let t = now.saturating_duration_since(self.started?);
        Some((t.as_secs_f32() / SLIDE.as_secs_f32()).min(1.0))
    }

    pub fn phase(&self, now: Instant, expanded: bool) -> f32 {
        match self.progress(now).filter(|_| expanded) {
            Some(t) => (1.0 - (1.0 - t).powi(3)).min(MAX_PHASE),
            None => 0.0,
        }
    }

    /// `Some` while an expanded visible chart is still sliding; folded cards never ask.
    pub fn repaint_after(&self, now: Instant, any_expanded_visible: bool) -> Option<Duration> {
        let sliding = self.progress(now).is_some_and(|t| t < 1.0);
        (any_expanded_visible && sliding).then_some(Duration::ZERO)
    }
}
