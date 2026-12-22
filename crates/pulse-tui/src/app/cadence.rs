//! When chart images go out: the 30-per-second limit and the sample schedule of CT-005 1.2.

use std::time::{Duration, Instant};

/// CT-005 allows 30 `place` calls per second; 34 ms apart is 29.4.
pub const PLACE_GAP: Duration = Duration::from_millis(34);

#[derive(Debug, Clone, Copy)]
pub struct Throttle {
    next: Instant,
}

impl Throttle {
    pub fn new(now: Instant) -> Self {
        Self { next: now }
    }

    pub fn ready(&self, now: Instant) -> bool {
        now >= self.next
    }

    pub fn mark(&mut self, now: Instant) {
        self.next = now + PLACE_GAP;
    }

    pub fn next(&self) -> Instant {
        self.next
    }
}

/// Samples between two scheduled redraws: `ceil(2 s / interval)`, and 1 from 2 s up.
pub fn every(interval: Duration) -> u32 {
    let n = 2_000_000_000u128.div_ceil(interval.as_nanos().max(1));
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Counts samples, not seconds, so timer jitter cannot skip a redraw (the model of ADR-006).
#[derive(Debug, Clone, Copy)]
pub struct Cadence {
    every: u32,
    left: u32,
}

impl Cadence {
    pub fn new(interval: Duration) -> Self {
        Self {
            every: every(interval),
            left: 0,
        }
    }

    /// Call once per sample: true when the charts are redrawn on this one. The first is.
    pub fn tick(&mut self) -> bool {
        if self.left == 0 {
            self.left = self.every - 1;
            true
        } else {
            self.left -= 1;
            false
        }
    }

    /// A redraw outside the schedule counts: the next scheduled one is `every` samples later.
    pub fn restart(&mut self) {
        self.left = self.every - 1;
    }
}
