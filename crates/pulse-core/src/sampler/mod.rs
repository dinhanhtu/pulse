//! Sampling cycle: one pass over the cheap sources, plus a process scan only while the
//! process panel is visible (BL-008).

pub mod battery;
mod cadence;
mod collect;
pub mod config;
pub mod cpu;
mod diag_cycle;
pub mod disk;
pub mod gpu;
mod handle;
pub mod mem;
pub mod mounts;
pub mod net;
pub mod sensors;
mod slow;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

pub use config::{SamplerConfig, SamplerError};
pub use handle::SamplerHandle;
use handle::{Shared, lock, park_until};

use crate::clock::{self, Clock};
use crate::diag::Roots;
use crate::history::History;
use crate::procs::cgroup::CgroupReader;
use crate::procs::scan::Scanner;
use crate::snapshot::{Snapshot, VisibleSet};

/// The first background cycle comes quickly so the window is not empty for a whole interval.
const FIRST_SAMPLE_DELAY: Duration = Duration::from_millis(250);
/// A delta this many intervals long means the machine slept or the thread stalled (DATA-002).
const GAP_FACTOR: f64 = 2.5;

pub struct Sampler {
    cfg: SamplerConfig,
    cgroup_root: PathBuf,
    shared: Arc<Shared>,
    cpu: cpu::CpuReader,
    disks: disk::DiskReader,
    nets: net::NetReader,
    slow: slow::Slow,
    scanner: Scanner,
    cgroup: CgroupReader,
    cadence: cadence::ScanCadence,
    diag: diag_cycle::DiagCycle,
    seq: u64,
    last: Instant,
    clock: Clock,
}

impl Sampler {
    /// Reads every counter once so the first real cycle already has a delta; that priming
    /// snapshot (seq 0, rates not fresh) is what `latest()` returns until then.
    pub fn new(cfg: SamplerConfig) -> Result<Self, SamplerError> {
        Self::with_statvfs(cfg, mounts::statvfs)
    }

    /// `statvfs` is injectable because fixture roots have no real mounts to ask.
    pub fn with_statvfs(
        cfg: SamplerConfig,
        statvfs: fn(&str) -> Option<mounts::Vfs>,
    ) -> Result<Self, SamplerError> {
        Self::with_clock(cfg, statvfs, clock::system())
    }

    /// `clock` stamps every counter read; tests script it to delay one read (CT-001 1.2).
    pub fn with_clock(
        cfg: SamplerConfig,
        statvfs: fn(&str) -> Option<mounts::Vfs>,
        mut clock: Clock,
    ) -> Result<Self, SamplerError> {
        cfg.validate()?;
        let now = clock();
        let blank = Arc::new(Snapshot::default());
        let shared = Arc::new(Shared {
            state: std::sync::Mutex::new((blank, Arc::new(History::new(cfg.history_cap)))),
            visible: std::sync::Mutex::new(VisibleSet::default()),
            scans: AtomicU64::new(0),
            diag_reads: AtomicU64::new(0),
            stop: AtomicBool::new(false),
        });
        let every = cfg.process_every();
        let roots = Roots {
            proc: cfg.procfs_root.clone(),
            sys: cfg.sysfs_root.clone(),
            cgroup: cfg.sysfs_root.join("fs/cgroup"),
        };
        let slow = slow::Slow::start(cfg.procfs_root.clone(), cfg.sysfs_root.clone(), statvfs);
        let mut s = Self {
            cgroup_root: cfg.sysfs_root.join("fs/cgroup"),
            cfg,
            shared,
            cpu: Default::default(),
            disks: Default::default(),
            nets: Default::default(),
            slow,
            scanner: Scanner::default(),
            cgroup: CgroupReader::default(),
            cadence: cadence::ScanCadence::new(every),
            diag: diag_cycle::DiagCycle::new(roots, every),
            seq: 0,
            last: now,
            clock,
        };
        let first = s.collect(Duration::ZERO);
        lock(&s.shared.state).0 = Arc::new(first);
        Ok(s)
    }

    pub fn set_visible(&mut self, v: VisibleSet) {
        *lock(&self.shared.visible) = v;
    }

    pub fn latest(&self) -> Arc<Snapshot> {
        lock(&self.shared.state).0.clone()
    }

    pub fn history(&self) -> Arc<History> {
        lock(&self.shared.state).1.clone()
    }

    pub fn process_scans(&self) -> u64 {
        self.shared.scans.load(Ordering::Relaxed)
    }

    pub fn diag_reads(&self) -> u64 {
        self.shared.diag_reads.load(Ordering::Relaxed)
    }

    /// One synchronous cycle. Never fails: an unreadable source is an absent entry.
    pub fn sample(&mut self) -> Arc<Snapshot> {
        let dt = (self.clock)().saturating_duration_since(self.last);
        self.seq += 1;
        let snap = Arc::new(self.collect(dt));
        let gap = dt.as_secs_f64() > self.cfg.interval.as_secs_f64() * GAP_FACTOR;
        let mut g = lock(&self.shared.state);
        Arc::make_mut(&mut g.1).push_cycle(&snap, gap);
        g.0 = snap.clone();
        snap
    }

    /// Runs the cycle on its own thread; `wake` fires once per new snapshot, so at most once
    /// per interval, and the front end never polls.
    pub fn spawn(mut self, wake: impl Fn() + Send + 'static) -> SamplerHandle {
        let shared = self.shared.clone();
        let interval = self.cfg.interval;
        let thread = thread::Builder::new()
            .name("pulse-sampler".into())
            .spawn(move || {
                let mut next = Instant::now() + FIRST_SAMPLE_DELAY;
                loop {
                    park_until(&self.shared.stop, next);
                    if self.shared.stop.load(Ordering::Relaxed) {
                        return;
                    }
                    self.sample();
                    wake();
                    // A cycle that overran must not trigger a burst of catch-up cycles.
                    next += interval;
                    if next < Instant::now() {
                        next = Instant::now() + interval;
                    }
                }
            })
            .expect("spawn sampler thread");
        SamplerHandle {
            shared,
            thread: Some(thread),
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_clock;

#[cfg(test)]
mod tests_cadence;

#[cfg(test)]
mod tests_diag;
