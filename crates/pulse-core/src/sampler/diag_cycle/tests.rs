use super::*;
use crate::diag::FindingKind;
use crate::diag::finding::HeldBackReason;
use std::path::PathBuf;

fn cycle(case: &str, every: u32) -> DiagCycle {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/diag")
        .join(case);
    DiagCycle::new(
        Roots {
            proc: d.join("proc"),
            sys: d.join("sys"),
            cgroup: d.join("cgroup"),
        },
        every,
    )
}

fn last(c: &mut DiagCycle, n: usize, busy: Option<f32>) -> Arc<Diagnosis> {
    (0..n)
        .map(|_| c.cycle(true, busy))
        .last()
        .flatten()
        .expect("open")
}

#[test]
fn the_sampler_s_cpu_figure_decides_whether_held_back_applies() {
    let busy = last(&mut cycle("held-back", 1), 4, Some(90.0));
    let f = busy
        .findings
        .iter()
        .find(|f| f.kind == FindingKind::CpuHeldBack)
        .expect("held back while busy");
    assert!(f.evidence.iter().any(|e| matches!(
        e,
        crate::diag::Evidence::HeldBack {
            reason: HeldBackReason::Governor,
            ..
        }
    )));
    assert!(
        last(&mut cycle("held-back", 1), 4, Some(10.0))
            .findings
            .is_empty(),
        "idle is correct"
    );
    assert!(
        last(&mut cycle("held-back", 1), 4, None)
            .findings
            .is_empty(),
        "unknown busy judges nothing"
    );
}

#[test]
fn drivers_are_read_once_per_open_and_cleared_on_fold() {
    let mut c = cycle("calm", 1);
    assert!(last(&mut c, 3, None).drivers.is_some());
    let a = last(&mut c, 1, None).drivers.clone().unwrap();
    let b = last(&mut c, 1, None).drivers.clone().unwrap();
    assert!(Arc::ptr_eq(&a, &b), "not re-read while open");
    assert!(c.cycle(false, None).is_none());
    let reopened = c.cycle(true, None).unwrap();
    assert!(reopened.drivers.is_some() && reopened.samples == 1);
    assert!(
        !Arc::ptr_eq(&reopened.drivers.clone().unwrap(), &a),
        "a new open reads again"
    );
}
