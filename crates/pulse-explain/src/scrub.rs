//! `Diagnosis` to the closed `ExplainInput`: classes and rounded numbers, no host string.

use pulse_core::diag::{Diagnosis, Evidence, Finding, Source};

use crate::class;
use crate::input::{ExplainInput, InputFinding, Machine, NumKey, SourceClass};

/// A rate or a percentage never needs more; it also keeps `as` from saturating oddly.
const MAX_VALUE: f32 = 1_000_000.0;

fn round(v: f32) -> u32 {
    if v.is_nan() {
        0
    } else {
        v.round().clamp(0.0, MAX_VALUE) as u32
    }
}

fn whole(v: u64) -> u32 {
    v.min(MAX_VALUE as u64) as u32
}

fn source_class(s: Source) -> SourceClass {
    match s {
        Source::Psi | Source::CgroupPsi => SourceClass::Pressure,
        Source::Vmstat => SourceClass::Memory,
        Source::Interrupts => SourceClass::Interrupts,
        Source::Throttle => SourceClass::Thermal,
        Source::Cpufreq => SourceClass::Frequency,
        Source::Blocks => SourceClass::Disk,
        Source::Gpu => SourceClass::Gpu,
    }
}

fn finding(f: &Finding) -> InputFinding {
    let mut out = InputFinding {
        kind: f.kind,
        severity: f.severity,
        nums: Vec::new(),
        who: f.unit.as_ref().map(class::who),
        device: None,
        irq: None,
        held_back: None,
    };
    for e in &f.evidence {
        evidence(e, &mut out);
    }
    out
}

fn evidence(e: &Evidence, out: &mut InputFinding) {
    use NumKey::*;
    let n = &mut out.nums;
    match e {
        Evidence::Psi { some10, full10 } => {
            n.push((PsiSome, round(*some10)));
            n.extend(full10.map(|v| (PsiFull, round(v))));
        }
        Evidence::Swap { in_pps, out_pps } => {
            n.extend([(SwapIn, round(*in_pps)), (SwapOut, round(*out_pps))]);
        }
        Evidence::Reclaim { direct_pps } => n.push((Reclaim, round(*direct_pps))),
        Evidence::Faults { major_pps } => n.push((MajorFaults, round(*major_pps))),
        Evidence::UnitSwap { bytes } => n.push((UnitSwapMib, whole(bytes >> 20))),
        Evidence::Disk {
            class,
            await_ms,
            iops,
            in_flight,
            nr_requests,
            ..
        } => {
            out.device = Some(*class);
            n.extend(await_ms.map(|v| (AwaitMs, round(v))));
            n.extend([
                (Iops, round(*iops)),
                (InFlight, whole(u64::from(*in_flight))),
                (QueueDepth, whole(u64::from(*nr_requests))),
            ]);
        }
        Evidence::Throttle { events, ms_per_10s } => {
            n.extend([
                (ThrottleEvents, whole(*events)),
                (ThrottleMs, round(*ms_per_10s)),
            ]);
        }
        Evidence::HeldBack {
            reason,
            cur_khz,
            max_khz,
            ..
        } => {
            out.held_back = Some(*reason);
            n.extend([
                (CurMhz, whole(u64::from(*cur_khz) / 1000)),
                (MaxMhz, whole(u64::from(*max_khz) / 1000)),
            ]);
        }
        Evidence::Irq {
            class,
            per_s,
            total_per_s,
            ..
        } => {
            out.irq = Some(*class);
            n.extend([
                (IrqPerS, round(*per_s)),
                (IrqTotalPerS, round(*total_per_s)),
            ]);
        }
        Evidence::Gpu {
            busy_pct,
            cur_mhz,
            max_mhz,
            ..
        } => {
            n.extend(busy_pct.map(|v| (GpuBusy, round(v))));
            n.extend(cur_mhz.map(|v| (GpuCurMhz, whole(u64::from(v)))));
            n.extend(max_mhz.map(|v| (GpuMaxMhz, whole(u64::from(v)))));
        }
    }
}

pub fn scrub(d: &Diagnosis, machine: &Machine) -> ExplainInput {
    let mut unavailable: Vec<SourceClass> = Vec::new();
    for c in d.unavailable.iter().map(|s| source_class(*s)) {
        if !unavailable.contains(&c) {
            unavailable.push(c);
        }
    }
    ExplainInput {
        machine: *machine,
        findings: d.findings.iter().map(finding).collect(),
        unavailable,
    }
}

#[cfg(test)]
mod tests;
