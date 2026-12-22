//! Keeps the process panel scrolled into view while it opens and its rows arrive.

use std::time::Duration;

/// The next sample may be up to the slowest interval (5 s) away, and the rows come with it.
const LIMIT_SECS: f64 = 6.0;
/// A scroll is animated by the clock: aimed at a panel that has stopped growing it still needs
/// this long to arrive, and the scroll is only applied while it is asked for.
const SETTLE_SECS: f64 = 0.5;
const POLL: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct Reveal {
    start: bool,
    until: f64,
    steady_since: Option<f64>,
    last_h: f32,
}

impl Reveal {
    pub fn request(&mut self) {
        self.start = true;
    }

    /// Whether this frame scrolls the panel into view; `now` is the frame's clock in seconds.
    pub fn active(&mut self, now: f64) -> bool {
        if std::mem::take(&mut self.start) {
            (self.until, self.steady_since) = (now + LIMIT_SECS, None);
        }
        now < self.until
    }

    /// Reports the finished frame. The reveal ends once the loaded panel has kept one height for
    /// `SETTLE_SECS`; the result is how long to wait for the next frame while it settles.
    pub fn observe(
        &mut self,
        now: f64,
        height: f32,
        loaded: bool,
        active: bool,
    ) -> Option<Duration> {
        let steady = loaded && (height - self.last_h).abs() < 0.5;
        self.last_h = height;
        if !active {
            return None;
        }
        if !steady {
            self.steady_since = None;
            return None;
        }
        let since = *self.steady_since.get_or_insert(now);
        if now - since >= SETTLE_SECS {
            self.until = 0.0;
            return None;
        }
        Some(POLL)
    }
}
