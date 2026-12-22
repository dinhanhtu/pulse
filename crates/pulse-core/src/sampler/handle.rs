//! State shared between the sampling thread and its readers, and the thread's handle.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use crate::history::History;
use crate::snapshot::{Snapshot, VisibleSet};

pub(super) struct Shared {
    pub state: Mutex<(Arc<Snapshot>, Arc<History>)>,
    pub visible: Mutex<VisibleSet>,
    pub scans: AtomicU64,
    pub diag_reads: AtomicU64,
    pub stop: AtomicBool,
}

pub(super) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic elsewhere must not take the display down with it: the data is plain values.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Dropping the handle stops and joins the thread.
pub struct SamplerHandle {
    pub(super) shared: Arc<Shared>,
    pub(super) thread: Option<JoinHandle<()>>,
}

impl SamplerHandle {
    pub fn latest(&self) -> Arc<Snapshot> {
        lock(&self.shared.state).0.clone()
    }

    /// Read view matching `latest()` (or newer); a cheap `Arc` clone.
    pub fn history(&self) -> Arc<History> {
        lock(&self.shared.state).1.clone()
    }

    pub fn set_visible(&self, v: VisibleSet) {
        *lock(&self.shared.visible) = v;
    }

    /// Number of `/proc/<pid>` scans so far.
    pub fn process_scans(&self) -> u64 {
        self.shared.scans.load(Ordering::Relaxed)
    }

    /// Number of diagnostic reads so far; stays put while the "why slow" card is folded.
    pub fn diag_reads(&self) -> u64 {
        self.shared.diag_reads.load(Ordering::Relaxed)
    }
}

impl Drop for SamplerHandle {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
            let _ = t.join();
        }
    }
}

pub(super) fn park_until(stop: &AtomicBool, deadline: std::time::Instant) {
    loop {
        let now = std::time::Instant::now();
        if stop.load(Ordering::Relaxed) || now >= deadline {
            return;
        }
        thread::park_timeout(deadline - now);
    }
}
