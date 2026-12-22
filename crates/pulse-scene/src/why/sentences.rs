//! Plain words for kinds, severities and unavailable sources. Nothing here depends on a number.

use pulse_core::diag::{FindingKind, Severity, Source};

/// Severity is always a word, never only a colour (FR-027).
pub fn severity_word(s: Severity) -> &'static str {
    match s {
        Severity::Info => "Note",
        Severity::Warning => "Slow",
        Severity::Critical => "Very slow",
    }
}

/// Lower case, for the headline: "Slow: memory".
pub(super) fn noun(k: FindingKind) -> &'static str {
    match k {
        FindingKind::MemoryPressure => "memory",
        FindingKind::IoPressure => "storage",
        FindingKind::CpuPressure => "CPU",
        FindingKind::ThermalThrottle => "heat",
        FindingKind::DiskLatency => "disk delay",
        FindingKind::InterruptLoad => "interrupts",
        FindingKind::GpuBusy => "GPU",
        FindingKind::CpuHeldBack => "CPU speed limit",
    }
}

/// Capitalised, for the row title.
pub fn title(k: FindingKind) -> &'static str {
    match k {
        FindingKind::MemoryPressure => "Memory",
        FindingKind::IoPressure => "Storage",
        FindingKind::CpuPressure => "CPU",
        FindingKind::ThermalThrottle => "Heat",
        FindingKind::DiskLatency => "Disk delay",
        FindingKind::InterruptLoad => "Interrupts",
        FindingKind::GpuBusy => "GPU",
        FindingKind::CpuHeldBack => "CPU speed limit",
    }
}

pub(super) fn sentence(k: FindingKind) -> &'static str {
    match k {
        FindingKind::MemoryPressure => "Programs are waiting for memory.",
        FindingKind::IoPressure => "Programs are waiting for the disk.",
        FindingKind::CpuPressure => "More work is ready than the CPU can run.",
        FindingKind::ThermalThrottle => "The CPU is slowing down to stay cool.",
        FindingKind::DiskLatency => "A disk is taking long to answer.",
        FindingKind::InterruptLoad => "Hardware is interrupting the CPU very often.",
        FindingKind::GpuBusy => "The graphics chip is working at its limit.",
        FindingKind::CpuHeldBack => "The CPU is kept slower than it can run.",
    }
}

pub(super) fn source(s: Source) -> &'static str {
    match s {
        Source::Psi => "pressure",
        Source::CgroupPsi => "per-app pressure",
        Source::Vmstat => "memory counters",
        Source::Interrupts => "interrupts",
        Source::Throttle => "heat",
        Source::Cpufreq => "CPU speed",
        Source::Blocks => "disks",
        Source::Gpu => "GPU",
    }
}
