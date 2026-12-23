//! What one diagnostic read produces (data-model.md "Collected data"). Plain numbers and enums.

use std::time::Instant;

use super::avail::Avail;
use crate::procs::UnitPath;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PsiLine {
    pub avg10: f32,
    pub total_us: u64,
}

/// `full` is absent where the kernel does not define it (older cpu files).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PsiPair {
    pub some: PsiLine,
    pub full: Option<PsiLine>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SysPsi {
    pub cpu: PsiPair,
    pub memory: PsiPair,
    pub io: PsiPair,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VmCounters {
    pub pswpin: u64,
    pub pswpout: u64,
    pub pgmajfault: u64,
    /// Sum of every `allocstall*` line.
    pub allocstall: u64,
    pub pgscan_direct: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrqSource {
    pub label: String,
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct IrqCounters {
    /// Logical CPU count from `/proc/interrupts` header (0 treated as 1 by rules).
    pub cpus: u32,
    pub total: u64,
    /// The busiest sources only (at most `MAX_IRQ_SOURCES`), by count.
    pub sources: Vec<IrqSource>,
    pub net_rx: u64,
    pub timer: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Throttle {
    /// Sum of the core and package throttle counts of every cpu.
    pub count: u64,
    pub time_ms: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FreqFacts {
    pub cur_khz: u32,
    pub max_khz: u32,
    pub cpuinfo_max_khz: u32,
    pub governor: String,
    pub no_turbo: Option<bool>,
    pub boost: Option<bool>,
    pub epp: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceClass {
    Nvme,
    Sata,
    Mmc,
    Virtual,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockStat {
    pub dev: String,
    pub class: DeviceClass,
    pub ios: u64,
    /// read plus write ticks (ms spent on requests).
    pub ticks_ms: u64,
    pub io_ticks_ms: u64,
    pub in_flight: u32,
    pub nr_requests: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuDriver {
    Amdgpu,
    I915,
    Xe,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpuFacts {
    pub driver: GpuDriver,
    pub busy_pct: Option<f32>,
    pub cur_mhz: Option<u32>,
    pub max_mhz: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Resource {
    Cpu,
    Memory,
    Io,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TopProc {
    pub comm: String,
    /// CPU ticks gained, resident bytes or io bytes gained, by the resource.
    pub measure: f64,
}

/// Where the descent of one resource ended.
#[derive(Debug, Clone, PartialEq)]
pub struct CulpritProbe {
    pub resource: Resource,
    pub unit: UnitPath,
    pub unit_some10: f32,
    pub unit_swap_bytes: Option<u64>,
    pub top: Option<TopProc>,
}

/// One diagnostic read. `at` is stamped right after the reads (CT-001 1.2).
#[derive(Debug, Clone, PartialEq)]
pub struct DiagSample {
    pub at: Instant,
    pub psi: Avail<SysPsi>,
    pub vm: Avail<VmCounters>,
    pub irq: Avail<IrqCounters>,
    pub throttle: Avail<Throttle>,
    pub freq: Avail<FreqFacts>,
    pub blocks: Avail<Vec<BlockStat>>,
    pub gpu: Avail<GpuFacts>,
    /// One probe per resource that was over its entry threshold; empty when the cgroup tree
    /// has no pressure files (then `Source::CgroupPsi` is reported by the engine as missing).
    pub culprits: Avail<Vec<CulpritProbe>>,
    /// Whole-machine busy percent from the sampler's CPU figure, filled in by the sampler: the
    /// diagnostic reads never open `/proc/stat` (FR-004). `None` where unknown.
    pub cpu_busy_pct: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub name: String,
    pub version: Option<String>,
    pub used_by: u32,
}

/// Read once per card open (FR-014); never raises a finding.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Drivers {
    pub modules: Vec<Module>,
}
