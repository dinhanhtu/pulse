//! The words a prompt may contain: everything the template can print, from one prompt per value.

use std::collections::BTreeSet;

use pulse_core::diag::finding::{HeldBackReason, IrqClass};
use pulse_core::diag::{DeviceClass, FindingKind, Severity};
use pulse_explain::input::{ExplainInput, InputFinding, Machine, NumKey, SourceClass, WhoClass};
use pulse_explain::prompt;

const MACHINE: Machine = Machine {
    cpus: 8,
    mem_gib: 16,
};

pub fn words(p: &str) -> BTreeSet<String> {
    p.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !w.chars().all(|c| c.is_ascii_digit()))
        .map(str::to_owned)
        .collect()
}

/// Every word the template can produce: one prompt per enum value, with every figure present.
pub fn vocabulary() -> BTreeSet<String> {
    let mut v = BTreeSet::new();
    let nums: Vec<_> = NumKey::ALL.iter().map(|k| (*k, 1)).collect();
    let whos = [
        WhoClass::UserSession,
        WhoClass::SystemService,
        WhoClass::Application,
        WhoClass::Container,
        WhoClass::Unknown,
    ];
    let devices = [
        DeviceClass::Nvme,
        DeviceClass::Sata,
        DeviceClass::Mmc,
        DeviceClass::Virtual,
        DeviceClass::Other,
    ];
    let irqs = [
        IrqClass::Storage,
        IrqClass::Network,
        IrqClass::Wireless,
        IrqClass::Gpu,
        IrqClass::Timer,
        IrqClass::Other,
    ];
    let helds = [
        HeldBackReason::Governor,
        HeldBackReason::ScalingMax,
        HeldBackReason::NoTurbo,
        HeldBackReason::BoostOff,
    ];
    let sources = [
        SourceClass::Pressure,
        SourceClass::Memory,
        SourceClass::Interrupts,
        SourceClass::Thermal,
        SourceClass::Frequency,
        SourceClass::Disk,
        SourceClass::Gpu,
    ];
    let base = |kind, severity| InputFinding {
        kind,
        severity,
        nums: nums.clone(),
        who: None,
        device: None,
        irq: None,
        held_back: None,
    };
    let mut add = |findings: Vec<InputFinding>, unavailable: Vec<SourceClass>| {
        v.extend(words(&prompt(&ExplainInput {
            machine: MACHINE,
            findings,
            unavailable,
        })));
    };
    add(vec![], vec![]);
    add(vec![], sources.to_vec());
    for k in FindingKind::ALL {
        for s in [Severity::Info, Severity::Warning, Severity::Critical] {
            add(vec![base(k, s)], vec![]);
        }
    }
    let k = FindingKind::ALL[0];
    for w in whos {
        add(
            vec![InputFinding {
                who: Some(w),
                ..base(k, Severity::Info)
            }],
            vec![],
        );
    }
    for d in devices {
        add(
            vec![InputFinding {
                device: Some(d),
                ..base(k, Severity::Info)
            }],
            vec![],
        );
    }
    for i in irqs {
        add(
            vec![InputFinding {
                irq: Some(i),
                ..base(k, Severity::Info)
            }],
            vec![],
        );
    }
    for h in helds {
        add(
            vec![InputFinding {
                held_back: Some(h),
                ..base(k, Severity::Info)
            }],
            vec![],
        );
    }
    add(vec![base(k, Severity::Info); 8], vec![]);
    v
}
