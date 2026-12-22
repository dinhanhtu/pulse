//! The closed input of the prompt (CT-007). It holds enums and rounded numbers only: no `String`
//! field exists, so a host name, unit, path or command line cannot be represented. That is the
//! privacy guarantee; the property test in `prompt.rs` confirms it on the built text.

use pulse_core::diag::finding::{HeldBackReason, IrqClass};
use pulse_core::diag::{DeviceClass, FindingKind, Severity};

/// What kind of group of processes is responsible, from the shape of its cgroup path only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhoClass {
    UserSession,
    SystemService,
    Application,
    Container,
    Unknown,
}

/// Classes of data source that could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceClass {
    Pressure,
    Memory,
    Interrupts,
    Thermal,
    Frequency,
    Disk,
    Gpu,
}

/// Every figure a finding can carry; a closed list, so a new figure is a reviewed change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumKey {
    PsiSome,
    PsiFull,
    SwapIn,
    SwapOut,
    Reclaim,
    MajorFaults,
    UnitSwapMib,
    AwaitMs,
    Iops,
    InFlight,
    QueueDepth,
    ThrottleEvents,
    ThrottleMs,
    CurMhz,
    MaxMhz,
    IrqPerS,
    IrqTotalPerS,
    GpuBusy,
    GpuCurMhz,
    GpuMaxMhz,
}

impl NumKey {
    pub const ALL: [NumKey; 20] = [
        Self::PsiSome,
        Self::PsiFull,
        Self::SwapIn,
        Self::SwapOut,
        Self::Reclaim,
        Self::MajorFaults,
        Self::UnitSwapMib,
        Self::AwaitMs,
        Self::Iops,
        Self::InFlight,
        Self::QueueDepth,
        Self::ThrottleEvents,
        Self::ThrottleMs,
        Self::CurMhz,
        Self::MaxMhz,
        Self::IrqPerS,
        Self::IrqTotalPerS,
        Self::GpuBusy,
        Self::GpuCurMhz,
        Self::GpuMaxMhz,
    ];
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputFinding {
    pub kind: FindingKind,
    pub severity: Severity,
    /// Rounded to whole numbers.
    pub nums: Vec<(NumKey, u32)>,
    pub who: Option<WhoClass>,
    pub device: Option<DeviceClass>,
    pub irq: Option<IrqClass>,
    pub held_back: Option<HeldBackReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Machine {
    pub cpus: u16,
    pub mem_gib: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExplainInput {
    pub machine: Machine,
    pub findings: Vec<InputFinding>,
    pub unavailable: Vec<SourceClass>,
}
