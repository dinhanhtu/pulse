use pulse_core::diag::finding::{HeldBackReason, IrqClass};
use pulse_core::diag::{DeviceClass, FindingKind, Severity};

use super::*;
use crate::input::{InputFinding, Machine, NumKey, SourceClass, WhoClass};

fn input(findings: Vec<InputFinding>, unavailable: Vec<SourceClass>) -> ExplainInput {
    ExplainInput {
        machine: Machine {
            cpus: 8,
            mem_gib: 16,
        },
        findings,
        unavailable,
    }
}

fn one(kind: FindingKind, nums: Vec<(NumKey, u32)>) -> InputFinding {
    InputFinding {
        kind,
        severity: Severity::Critical,
        nums,
        who: None,
        device: None,
        irq: None,
        held_back: None,
    }
}

#[test]
fn the_fixed_rules_are_always_stated() {
    let p = prompt(&input(vec![], vec![]));
    for must in [
        "facts",
        "kernel counters",
        "Do not invent",
        "at most 6 sentences",
        "at most 3 safe next steps",
        "8 logical CPUs",
        "16 GiB",
    ] {
        assert!(p.contains(must), "{must:?} missing from {p}");
    }
}

#[test]
fn no_findings_says_nothing_is_wrong_and_unavailable_data_says_so() {
    let calm = prompt(&input(vec![], vec![]));
    assert!(
        calm.contains("No findings: say that nothing is wrong"),
        "{calm}"
    );
    let blind = prompt(&input(
        vec![],
        vec![SourceClass::Pressure, SourceClass::Disk],
    ));
    assert!(
        blind.contains("Could not be read: pressure counters, disk counters"),
        "{blind}"
    );
    assert!(blind.contains("say the check was incomplete"), "{blind}");
}

#[test]
fn a_finding_line_carries_kind_severity_numbers_and_classes() {
    let mut f = one(
        FindingKind::DiskLatency,
        vec![(NumKey::AwaitMs, 31), (NumKey::Iops, 220)],
    );
    f.device = Some(DeviceClass::Nvme);
    f.who = Some(WhoClass::Application);
    let p = prompt(&input(vec![f], vec![]));
    assert!(p.contains("critical slow disk responses"), "{p}");
    assert!(p.contains("average wait per request 31 ms"), "{p}");
    assert!(p.contains("requests 220 per second"), "{p}");
    assert!(p.contains("an application"), "{p}");
    assert!(p.contains("NVMe disk"), "{p}");
}

#[test]
fn the_worst_case_stays_within_2_kib() {
    let all = NumKey::ALL
        .iter()
        .map(|k| (*k, 999_999))
        .collect::<Vec<_>>();
    let findings = FindingKind::ALL
        .iter()
        .map(|k| {
            let mut f = one(*k, all.clone());
            f.who = Some(WhoClass::SystemService);
            f.device = Some(DeviceClass::Virtual);
            f.irq = Some(IrqClass::Wireless);
            f.held_back = Some(HeldBackReason::NoTurbo);
            f
        })
        .collect();
    let p = prompt(&input(findings, vec![SourceClass::Gpu; 7]));
    assert!(p.len() <= 2048, "{} bytes", p.len());
    assert!(p.contains("more findings"), "the cut is stated: {p}");
}
