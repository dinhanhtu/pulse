//! One cycle's reads, in the order that keeps every rate aligned with `Snapshot::at`.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

use super::{Sampler, lock, mem};
use crate::procs::ProcTable;
use crate::procs::cgroup::CgroupReader;
use crate::snapshot::Snapshot;

impl Sampler {
    pub(super) fn collect(&mut self, dt: Duration) -> Snapshot {
        let at = (self.clock)();
        self.last = at;
        let v = *lock(&self.shared.visible);
        let (proc_root, sys_root) = (&self.cfg.procfs_root, &self.cfg.sysfs_root);
        // Counters are read first and the slow process scan last: a scan of a few hundred
        // processes takes 10-30 ms and would otherwise shift every other read away from `at`,
        // skewing each rate by that much per second.
        let cpu = self.cpu.read(proc_root, sys_root, v.cpu_detail);
        let mem = mem::read(proc_root);
        let disks = self
            .disks
            .read_devices(proc_root, &mut *self.clock, v.disks_detail);
        let nets = self
            .nets
            .read(proc_root, sys_root, &mut *self.clock, v.net_detail);
        let slow = self.slow.get();
        let procs = if v.processes {
            Some(self.cadence.held().unwrap_or_else(|| {
                let table = Arc::new(self.scan_processes());
                self.cadence.keep(table.clone());
                table
            }))
        } else {
            self.cadence.reset();
            // Counters from before a pause would turn the next scan into a CPU spike.
            self.scanner.forget_rates();
            self.cgroup = CgroupReader::default();
            None
        };
        let diag = self
            .diag
            .cycle(v.why_slow, cpu.fresh.then_some(cpu.total_pct));
        self.shared
            .diag_reads
            .store(self.diag.reads(), Ordering::Relaxed);
        Snapshot {
            seq: self.seq,
            at,
            wall: SystemTime::now(),
            dt,
            cpu,
            mem,
            disks,
            fs: slow.fs,
            nets,
            temps: slow.temps,
            battery: slow.battery,
            gpu: slow.gpu,
            procs,
            diag,
        }
    }

    /// Every process and every cgroup is stamped at its own read (CT-001 1.2), so the slow scan
    /// cannot skew a rate however long it takes or however much it varies between cycles.
    fn scan_processes(&mut self) -> ProcTable {
        let entries = self.scanner.scan(&self.cfg.procfs_root, &mut *self.clock);
        self.shared
            .scans
            .store(self.scanner.scans(), Ordering::Relaxed);
        self.cgroup
            .table(entries, &self.cgroup_root, &mut *self.clock)
    }
}
