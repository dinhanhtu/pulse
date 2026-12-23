//! Immutable per-cycle sample structs (PLS-MON-CT-001, data-model.md).
//!
//! Rate fields hold the last good value when a counter reset drops a delta (BL-002); `fresh`
//! says whether the number came from a real delta in this cycle, so history can record a gap
//! instead of plotting a stale value.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use crate::diag::Diagnosis;
use crate::procs::ProcTable;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CoreSample {
    /// 0..100 of that single core.
    pub pct: f32,
    pub freq_khz: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CpuSample {
    /// 0..100 of all cores together.
    pub total_pct: f32,
    pub per_core: Vec<CoreSample>,
    pub fresh: bool,
}

/// All sizes in bytes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemSample {
    pub total: u64,
    pub used: u64,
    pub cached: u64,
    pub buffers: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiskSample {
    pub dev: String,
    pub read_bps: f64,
    pub write_bps: f64,
    pub busy_pct: Option<f32>,
    pub fresh: bool,
}

/// One entry per filesystem: `fs_uuid` is the btrfs fsid when known, else the source device.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FsSample {
    pub mount: String,
    pub fs_uuid: String,
    pub total: u64,
    pub used: u64,
    pub avail: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NetSample {
    pub iface: String,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub up: bool,
    pub fresh: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TempSample {
    pub label: String,
    pub celsius: f32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BatterySample {
    pub pct: f32,
    pub charging: bool,
    pub watts: Option<f32>,
    pub eta_min: Option<u32>,
    pub health_pct: Option<f32>,
    pub cycles: Option<u32>,
}

/// Present only when an unprivileged utilisation counter is readable (E-1).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GpuSample {
    pub util_pct: f32,
    pub vram_used: Option<u64>,
    pub vram_total: Option<u64>,
    pub cur_mhz: Option<u32>,
    pub max_mhz: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub seq: u64,
    pub at: Instant,
    pub wall: SystemTime,
    /// Measured elapsed time since the previous sample; every rate divides by this.
    pub dt: Duration,
    pub cpu: CpuSample,
    pub mem: MemSample,
    pub disks: Vec<DiskSample>,
    pub fs: Vec<FsSample>,
    pub nets: Vec<NetSample>,
    pub temps: Vec<TempSample>,
    pub battery: Option<BatterySample>,
    pub gpu: Option<GpuSample>,
    /// `Some` only while the process panel is visible (BL-008).
    pub procs: Option<Arc<ProcTable>>,
    /// `Some` only while the "why slow" card is open (FR-025); repeated, as the same `Arc`, on the
    /// cycles between two diagnostic reads.
    pub diag: Option<Arc<Diagnosis>>,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            seq: 0,
            at: Instant::now(),
            wall: SystemTime::now(),
            dt: Duration::ZERO,
            cpu: CpuSample::default(),
            mem: MemSample::default(),
            disks: Vec::new(),
            fs: Vec::new(),
            nets: Vec::new(),
            temps: Vec::new(),
            battery: None,
            gpu: None,
            procs: None,
            diag: None,
        }
    }
}

/// Which optional sections the front end currently shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VisibleSet {
    pub cpu_detail: bool,
    pub disks_detail: bool,
    pub net_detail: bool,
    pub processes: bool,
    pub why_slow: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn snapshot_is_shareable_across_threads() {
        assert_send_sync::<Snapshot>();
        assert_send_sync::<std::sync::Arc<Snapshot>>();
    }

    #[test]
    fn nothing_is_visible_by_default() {
        // DATA-001 / BL-008: lazy sampling starts with every optional section off.
        let v = VisibleSet::default();
        assert!(!(v.cpu_detail || v.disks_detail || v.net_detail || v.processes || v.why_slow));
        assert!(Snapshot::default().procs.is_none() && Snapshot::default().diag.is_none());
    }
}
