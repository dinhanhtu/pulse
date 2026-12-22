//! The "why slow" reads inside the sampling cycle: only while the card is open, every
//! `ceil(2 s / interval)` cycles (FR-024), and none at all while it is folded (FR-025).

use std::sync::Arc;

use crate::diag::cgroup_probe::Prober;
use crate::diag::read::{drivers, read_sample};
use crate::diag::{Diagnoser, Diagnosis, Roots};

pub(super) struct DiagCycle {
    roots: Roots,
    prober: Prober,
    diagnoser: Diagnoser,
    every: u32,
    since: u32,
    last: Option<Arc<Diagnosis>>,
    reads: u64,
}

impl DiagCycle {
    pub fn new(roots: Roots, every: u32) -> Self {
        Self {
            roots,
            prober: Prober::default(),
            diagnoser: Diagnoser::default(),
            every,
            since: 0,
            last: None,
            reads: 0,
        }
    }

    pub fn reads(&self) -> u64 {
        self.reads
    }

    /// `busy` is the sampler's own CPU figure: `/proc/stat` is not on the allow-list (FR-004).
    pub fn cycle(&mut self, open: bool, busy: Option<f32>) -> Option<Arc<Diagnosis>> {
        if !open {
            self.fold();
            return None;
        }
        self.since += 1;
        if let Some(held) = self.last.as_ref().filter(|_| self.since < self.every) {
            return Some(held.clone());
        }
        if self.last.is_none() {
            let d = drivers::read(&self.roots.proc, &self.roots.sys);
            self.diagnoser.set_drivers(Arc::new(d));
        }
        let mut sample = read_sample(&self.roots, &mut self.prober);
        sample.cpu_busy_pct = busy;
        self.reads += 1;
        self.since = 0;
        let out = Arc::new(self.diagnoser.push(sample));
        self.last = Some(out.clone());
        Some(out)
    }

    /// A fold forgets everything: the next open warms up again and re-reads the drivers.
    fn fold(&mut self) {
        if self.last.take().is_some() {
            self.diagnoser.reset();
            self.prober = Prober::default();
        }
        self.since = 0;
    }
}

#[cfg(test)]
mod tests;
