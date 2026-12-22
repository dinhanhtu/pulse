//! Template `explain-v1`: fixed text plus words and numbers taken from the closed input. Every
//! word that is not a digit comes from a `&'static str` in this file (CT-007, FR-030).

use pulse_core::diag::finding::{HeldBackReason, IrqClass};
use pulse_core::diag::{DeviceClass, FindingKind, Severity};

use crate::input::{ExplainInput, InputFinding, NumKey, SourceClass, WhoClass};

/// Hard ceiling of the whole prompt (FR-032).
pub const MAX_BYTES: usize = 2048;

const HEAD: &str = "You explain to the owner, in plain language, why a Linux computer may feel slow. \
The findings below are facts measured from kernel counters. Do not invent causes, program names or \
numbers that are not listed. Use at most 6 sentences and give at most 3 safe next steps.";

fn kind(k: FindingKind) -> &'static str {
    match k {
        FindingKind::MemoryPressure => "memory pressure",
        FindingKind::IoPressure => "disk wait pressure",
        FindingKind::CpuPressure => "CPU pressure",
        FindingKind::ThermalThrottle => "thermal throttling",
        FindingKind::DiskLatency => "slow disk responses",
        FindingKind::InterruptLoad => "heavy interrupt load",
        FindingKind::GpuBusy => "busy graphics chip",
        FindingKind::CpuHeldBack => "CPU held below its speed",
    }
}

fn severity(s: Severity) -> &'static str {
    match s {
        Severity::Info => "info",
        Severity::Warning => "warning",
        Severity::Critical => "critical",
    }
}

/// Label and unit of a figure.
fn num(k: NumKey) -> (&'static str, &'static str) {
    match k {
        NumKey::PsiSome => ("time some tasks waited", "percent"),
        NumKey::PsiFull => ("time all tasks waited", "percent"),
        NumKey::SwapIn => ("swap-in", "pages per second"),
        NumKey::SwapOut => ("swap-out", "pages per second"),
        NumKey::Reclaim => ("direct reclaim", "pages per second"),
        NumKey::MajorFaults => ("major page faults", "per second"),
        NumKey::UnitSwapMib => ("swap held by the group", "MiB"),
        NumKey::AwaitMs => ("average wait per request", "ms"),
        NumKey::Iops => ("requests", "per second"),
        NumKey::InFlight => ("requests in flight", ""),
        NumKey::QueueDepth => ("queue depth", ""),
        NumKey::ThrottleEvents => ("throttle events", ""),
        NumKey::ThrottleMs => ("throttled time per 10 seconds", "ms"),
        NumKey::CurMhz => ("current speed", "MHz"),
        NumKey::MaxMhz => ("allowed speed", "MHz"),
        NumKey::IrqPerS => ("this source", "interrupts per second"),
        NumKey::IrqTotalPerS => ("all sources", "interrupts per second"),
        NumKey::GpuBusy => ("graphics busy", "percent"),
        NumKey::GpuCurMhz => ("graphics speed", "MHz"),
        NumKey::GpuMaxMhz => ("graphics maximum", "MHz"),
    }
}

fn who(w: WhoClass) -> &'static str {
    match w {
        WhoClass::UserSession => "a user session",
        WhoClass::SystemService => "a system service",
        WhoClass::Application => "an application",
        WhoClass::Container => "a container",
        WhoClass::Unknown => "an unknown group",
    }
}

fn device(d: DeviceClass) -> &'static str {
    match d {
        DeviceClass::Nvme => "NVMe disk",
        DeviceClass::Sata => "SATA disk",
        DeviceClass::Mmc => "memory card",
        DeviceClass::Virtual => "virtual disk",
        DeviceClass::Other => "other disk",
    }
}

fn irq(c: IrqClass) -> &'static str {
    match c {
        IrqClass::Storage => "storage",
        IrqClass::Network => "network",
        IrqClass::Wireless => "wireless",
        IrqClass::Gpu => "graphics",
        IrqClass::Timer => "timer",
        IrqClass::Other => "other",
    }
}

fn held(r: HeldBackReason) -> &'static str {
    match r {
        HeldBackReason::Governor => "the power governor",
        HeldBackReason::ScalingMax => "a lowered maximum speed",
        HeldBackReason::NoTurbo => "turbo switched off",
        HeldBackReason::BoostOff => "boost switched off",
    }
}

fn source(s: SourceClass) -> &'static str {
    match s {
        SourceClass::Pressure => "pressure counters",
        SourceClass::Memory => "memory counters",
        SourceClass::Interrupts => "interrupt counters",
        SourceClass::Thermal => "thermal counters",
        SourceClass::Frequency => "frequency data",
        SourceClass::Disk => "disk counters",
        SourceClass::Gpu => "graphics data",
    }
}

fn line(f: &InputFinding) -> String {
    let figures: Vec<String> = f
        .nums
        .iter()
        .map(|(k, v)| {
            let (label, unit) = num(*k);
            format!("{label} {v} {unit}").trim_end().to_owned()
        })
        .collect();
    let mut s = format!(
        "- {} {}: {}",
        severity(f.severity),
        kind(f.kind),
        figures.join(", ")
    );
    let extras = [
        f.who.map(|w| format!("responsible: {}", who(w))),
        f.device.map(|d| format!("device: {}", device(d))),
        f.irq.map(|c| format!("source: {}", irq(c))),
        f.held_back.map(|r| format!("held back by {}", held(r))),
    ];
    for e in extras.into_iter().flatten() {
        s.push_str("; ");
        s.push_str(&e);
    }
    s.push('.');
    s
}

pub fn prompt(i: &ExplainInput) -> String {
    let mut out = format!(
        "{HEAD}\nMachine: {} logical CPUs, {} GiB of memory.\n",
        i.machine.cpus, i.machine.mem_gib
    );
    let mut tail = String::new();
    if !i.unavailable.is_empty() {
        let names: Vec<_> = i.unavailable.iter().map(|s| source(*s)).collect();
        tail = format!(
            "Could not be read: {}. If a source could not be read, say the check was incomplete.\n",
            names.join(", ")
        );
    }
    if i.findings.is_empty() {
        out.push_str("No findings: say that nothing is wrong.\n");
    } else {
        out.push_str("Findings, most important first:\n");
    }
    // Room for the "more findings" note, so the ceiling holds however many findings there are.
    let room = MAX_BYTES.saturating_sub(out.len() + tail.len() + 40);
    let mut used = 0;
    let mut listed = 0;
    for f in &i.findings {
        let l = line(f);
        if used + l.len() + 1 > room {
            break;
        }
        out.push_str(&l);
        out.push('\n');
        used += l.len() + 1;
        listed += 1;
    }
    let rest = i.findings.len() - listed;
    if rest > 0 {
        out.push_str(&format!("{rest} more findings are not listed.\n"));
    }
    out.push_str(&tail);
    out
}

#[cfg(test)]
mod tests;
