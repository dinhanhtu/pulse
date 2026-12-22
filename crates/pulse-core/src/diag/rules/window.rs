//! The last few samples a rule may look at. Rates need two; the throttle rule needs four.

use std::collections::VecDeque;

use crate::diag::types::DiagSample;

use super::table::THROTTLE_WINDOW_SAMPLES;

pub const KEEP: usize = THROTTLE_WINDOW_SAMPLES + 1;

#[derive(Debug, Default)]
pub struct Window {
    samples: VecDeque<DiagSample>,
}

impl Window {
    pub fn push(&mut self, s: DiagSample) {
        if self.samples.len() == KEEP {
            self.samples.pop_front();
        }
        self.samples.push_back(s);
    }

    /// A rate needs two reads; before that nothing can be judged (FR-021).
    pub fn has_pair(&self) -> bool {
        self.samples.len() >= 2
    }

    pub fn cur(&self) -> Option<&DiagSample> {
        self.samples.back()
    }

    pub fn prev(&self) -> Option<&DiagSample> {
        self.samples
            .len()
            .checked_sub(2)
            .and_then(|i| self.samples.get(i))
    }

    /// The newest `n` samples, oldest first.
    pub fn last(&self, n: usize) -> impl Iterator<Item = &DiagSample> {
        self.samples
            .iter()
            .skip(self.samples.len().saturating_sub(n))
    }

    /// Seconds between the two newest samples, from their monotonic stamps.
    pub fn secs(&self) -> Option<f32> {
        let d = self.cur()?.at.checked_duration_since(self.prev()?.at)?;
        (!d.is_zero()).then_some(d.as_secs_f32())
    }

    /// Per-second change of a counter between the two newest samples. A counter that went
    /// backwards (reset, hot-unplug) counts as no change, not as a huge rate.
    pub fn rate(&self, f: impl Fn(&DiagSample) -> Option<u64>) -> Option<f32> {
        let (a, b) = (f(self.prev()?)?, f(self.cur()?)?);
        Some(b.saturating_sub(a) as f32 / self.secs()?)
    }
}
