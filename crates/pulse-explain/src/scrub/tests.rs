use pulse_core::diag::finding::{HeldBackReason, IrqClass};
use pulse_core::diag::{DeviceClass, GpuDriver};
use pulse_core::diag::{Evidence, Finding, FindingKind, Severity, Source};
use pulse_core::procs::UnitPath;

use super::*;
use crate::input::{NumKey, WhoClass};

const M: Machine = Machine {
    cpus: 8,
    mem_gib: 16,
};

fn finding(kind: FindingKind, evidence: Vec<Evidence>, unit: Option<&str>) -> Finding {
    Finding {
        kind,
        severity: Severity::Warning,
        evidence,
        unit: unit.map(UnitPath::parse),
        process: Some("proc-a".to_owned()),
        raised_at_sample: 3,
    }
}

fn diag(findings: Vec<Finding>, unavailable: Vec<Source>) -> Diagnosis {
    Diagnosis {
        ready: true,
        samples: 4,
        findings,
        unavailable,
        ..Diagnosis::default()
    }
}

#[test]
fn numbers_are_rounded_and_the_unit_becomes_a_class() {
    let f = finding(
        FindingKind::MemoryPressure,
        vec![
            Evidence::Psi {
                some10: 41.6,
                full10: Some(12.2),
            },
            Evidence::Swap {
                in_pps: 99.5,
                out_pps: 0.4,
            },
            Evidence::UnitSwap {
                bytes: 5 * 1024 * 1024 + 700,
            },
        ],
        Some("/system.slice/svc-a.service"),
    );
    let i = scrub(&diag(vec![f], vec![]), &M);
    let g = &i.findings[0];
    assert_eq!(g.who, Some(WhoClass::SystemService));
    assert_eq!(
        g.nums,
        vec![
            (NumKey::PsiSome, 42),
            (NumKey::PsiFull, 12),
            (NumKey::SwapIn, 100),
            (NumKey::SwapOut, 0),
            (NumKey::UnitSwapMib, 5),
        ]
    );
    assert_eq!(i.machine, M);
}

#[test]
fn device_irq_and_held_back_reduce_to_their_enums() {
    let disk = finding(
        FindingKind::DiskLatency,
        vec![Evidence::Disk {
            dev: "blk0".to_owned(),
            class: DeviceClass::Nvme,
            await_ms: Some(31.4),
            iops: 220.0,
            in_flight: 4,
            nr_requests: 64,
        }],
        None,
    );
    let irq = finding(
        FindingKind::InterruptLoad,
        vec![Evidence::Irq {
            label: "dev-a".to_owned(),
            class: IrqClass::Network,
            per_s: 9000.4,
            total_per_s: 12000.0,
        }],
        None,
    );
    let held = finding(
        FindingKind::CpuHeldBack,
        vec![Evidence::HeldBack {
            reason: HeldBackReason::Governor,
            cur_khz: 800_000,
            max_khz: 3_600_000,
            governor: "gov-a".to_owned(),
        }],
        None,
    );
    let i = scrub(&diag(vec![disk, irq, held], vec![]), &M);
    assert_eq!(i.findings[0].device, Some(DeviceClass::Nvme));
    assert!(i.findings[0].nums.contains(&(NumKey::AwaitMs, 31)));
    assert_eq!(i.findings[1].irq, Some(IrqClass::Network));
    assert_eq!(i.findings[2].held_back, Some(HeldBackReason::Governor));
    assert!(i.findings[2].nums.contains(&(NumKey::CurMhz, 800)));
    assert!(i.findings[2].nums.contains(&(NumKey::MaxMhz, 3600)));
}

#[test]
fn unavailable_sources_become_classes_without_duplicates() {
    let i = scrub(
        &diag(
            vec![],
            vec![Source::Psi, Source::CgroupPsi, Source::Throttle],
        ),
        &M,
    );
    assert_eq!(
        i.unavailable,
        vec![SourceClass::Pressure, SourceClass::Thermal]
    );
}

#[test]
fn nan_negative_and_huge_values_stay_in_range() {
    let f = finding(
        FindingKind::GpuBusy,
        vec![Evidence::Gpu {
            driver: GpuDriver::I915,
            busy_pct: Some(f32::NAN),
            cur_mhz: Some(u32::MAX),
            max_mhz: None,
        }],
        None,
    );
    let g = &scrub(&diag(vec![f], vec![]), &M).findings[0];
    assert!(g.nums.contains(&(NumKey::GpuBusy, 0)));
    assert!(g.nums.iter().all(|(_, v)| *v <= 1_000_000));
}
