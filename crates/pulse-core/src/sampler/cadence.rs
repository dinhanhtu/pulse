//! Process-scan cadence (CT-001 1.4): counting cycles instead of comparing times, so timer
//! jitter can never turn a 2 s spacing into 3 s.

use std::sync::Arc;

use crate::procs::ProcTable;

#[derive(Default)]
pub(super) struct ScanCadence {
    every: u32,
    since: u32,
    last: Option<Arc<ProcTable>>,
}

impl ScanCadence {
    pub fn new(every: u32) -> Self {
        Self {
            every,
            ..Self::default()
        }
    }

    /// Counts one cycle with the panel open: the last scan's table when no scan is due.
    pub fn held(&mut self) -> Option<Arc<ProcTable>> {
        self.since += 1;
        self.last
            .as_ref()
            .filter(|_| self.since < self.every)
            .cloned()
    }

    pub fn keep(&mut self, table: Arc<ProcTable>) {
        self.since = 0;
        self.last = Some(table);
    }

    /// Panel closed: the next open scans on its first cycle.
    pub fn reset(&mut self) {
        self.since = 0;
        self.last = None;
    }
}
