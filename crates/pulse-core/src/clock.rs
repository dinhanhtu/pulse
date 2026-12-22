//! Injectable monotonic clock (CT-001 1.2): every rate source stamps its own read, so a rate is
//! the counter delta over the time between the two reads of that counter and never over the time
//! between two cycle starts.

use std::time::Instant;

/// Called right after a counter has been read.
pub type Now<'a> = &'a mut dyn FnMut() -> Instant;

/// The clock a `Sampler` owns; tests replace it to script slow reads.
pub type Clock = Box<dyn FnMut() -> Instant + Send>;

pub fn system() -> Clock {
    Box::new(Instant::now)
}

/// Seconds from `prev` to `at`; zero when there is no earlier read.
pub fn secs_between(prev: Option<Instant>, at: Instant) -> f64 {
    prev.map_or(0.0, |p| at.saturating_duration_since(p).as_secs_f64())
}

/// A clock that returns `base + offsets[n]` on its nth call and panics when the script runs out.
#[cfg(test)]
pub fn scripted(base: Instant, offsets: &[f64]) -> impl FnMut() -> Instant + use<> {
    let mut it = Vec::from(offsets).into_iter();
    move || base + std::time::Duration::from_secs_f64(it.next().expect("clock script exhausted"))
}
