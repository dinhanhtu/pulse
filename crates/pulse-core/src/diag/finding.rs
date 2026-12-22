//! What the engine says: typed findings with numbers, never sentences (the scene writes those).

use std::sync::Arc;

use super::avail::Source;
use super::types::{DeviceClass, Drivers, GpuDriver};
use crate::procs::UnitPath;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

/// Declared in rank priority order (FR-018): memory, io, cpu, thermal, disk, interrupts, gpu,
/// held-back. `priority()` is the position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FindingKind {
    MemoryPressure,
    IoPressure,
    CpuPressure,
    ThermalThrottle,
    DiskLatency,
    InterruptLoad,
    GpuBusy,
    CpuHeldBack,
}

impl FindingKind {
    pub const ALL: [FindingKind; 8] = [
        Self::MemoryPressure,
        Self::IoPressure,
        Self::CpuPressure,
        Self::ThermalThrottle,
        Self::DiskLatency,
        Self::InterruptLoad,
        Self::GpuBusy,
        Self::CpuHeldBack,
    ];

    pub fn priority(self) -> usize {
        Self::ALL
            .iter()
            .position(|k| *k == self)
            .unwrap_or(usize::MAX)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldBackReason {
    Governor,
    ScalingMax,
    NoTurbo,
    BoostOff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IrqClass {
    Storage,
    Network,
    Wireless,
    Gpu,
    Timer,
    #[default]
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Evidence {
    Psi {
        some10: f32,
        full10: Option<f32>,
    },
    Swap {
        in_pps: f32,
        out_pps: f32,
    },
    Reclaim {
        direct_pps: f32,
    },
    Faults {
        major_pps: f32,
    },
    UnitSwap {
        bytes: u64,
    },
    Disk {
        dev: String,
        class: DeviceClass,
        await_ms: Option<f32>,
        iops: f32,
        in_flight: u32,
        nr_requests: u32,
    },
    Throttle {
        events: u64,
        ms_per_10s: f32,
    },
    HeldBack {
        reason: HeldBackReason,
        cur_khz: u32,
        max_khz: u32,
        governor: String,
    },
    Irq {
        label: String,
        class: IrqClass,
        per_s: f32,
        total_per_s: f32,
    },
    Gpu {
        driver: GpuDriver,
        busy_pct: Option<f32>,
        cur_mhz: Option<u32>,
        max_mhz: Option<u32>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: FindingKind,
    pub severity: Severity,
    pub evidence: Vec<Evidence>,
    pub unit: Option<UnitPath>,
    /// Process name: shown locally, never sent anywhere (CT-007).
    pub process: Option<String>,
    /// Samples since the finding was raised, so the card can say how long it has lasted.
    pub raised_at_sample: u32,
}

/// The figures shown with "Nothing is slowing this PC right now".
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalmFacts {
    pub cpu_some10: f32,
    pub memory_some10: f32,
    pub io_some10: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Diagnosis {
    /// False until 2 samples exist: rates need two reads (FR-021).
    pub ready: bool,
    pub samples: u32,
    /// Seconds between the two newest samples, for the card's "clears after" note.
    pub step_secs: Option<f32>,
    /// At most 8, ranked.
    pub findings: Vec<Finding>,
    /// Present only when ready, nothing is active and no needed source is unavailable (FR-022).
    pub calm: Option<CalmFacts>,
    pub unavailable: Vec<Source>,
    pub drivers: Option<Arc<Drivers>>,
}
