//! Frame-interval log for TC-013 and `--debug`: how long consecutive frames of one burst took.

use std::collections::VecDeque;
use std::time::Instant;

#[cfg(test)]
mod tests;

/// Most recent frame intervals kept.
pub const CAP: usize = 600;
/// A longer gap means the loop went idle; the next frame starts a new burst.
const BURST_GAP_MS: f32 = 100.0;
const BUDGET_MS: f32 = 1000.0 / 60.0;

#[derive(Debug, Default)]
pub struct FrameStats {
    last: Option<Instant>,
    drawn: u64,
    ms: VecDeque<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    pub frames: usize,
    pub p50_ms: f32,
    pub p99_ms: f32,
    pub max_ms: f32,
    /// Frames that missed the 60 Hz budget.
    pub dropped: usize,
}

impl FrameStats {
    /// Frames painted so far, idle gaps included.
    pub fn drawn(&self) -> u64 {
        self.drawn
    }

    pub fn tick(&mut self, now: Instant) {
        self.drawn += 1;
        if let Some(prev) = self.last.replace(now) {
            let ms = now.saturating_duration_since(prev).as_secs_f32() * 1000.0;
            if ms <= BURST_GAP_MS {
                if self.ms.len() == CAP {
                    self.ms.pop_front();
                }
                self.ms.push_back(ms);
            }
        }
    }

    pub fn report(&self) -> Report {
        let mut v: Vec<f32> = self.ms.iter().copied().collect();
        v.sort_by(f32::total_cmp);
        let at = |q: f32| {
            v.get(((v.len() as f32 * q).ceil() as usize).saturating_sub(1))
                .copied()
                .unwrap_or(0.0)
        };
        Report {
            frames: v.len(),
            p50_ms: at(0.5),
            p99_ms: at(0.99),
            max_ms: v.last().copied().unwrap_or(0.0),
            dropped: v.iter().filter(|&&m| m > BUDGET_MS + 0.5).count(),
        }
    }
}
