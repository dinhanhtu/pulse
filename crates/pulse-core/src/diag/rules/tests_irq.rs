use super::tests::win;
use super::*;
use crate::diag::avail::Avail;
use crate::diag::finding::{Evidence, IrqClass, Severity::*};
use crate::diag::testkit::*;
use crate::diag::types::*;

#[test]
fn interrupt_rates_come_from_two_reads_and_name_the_class() {
    let c = Clock::new();
    let storm = |per_s: f32| {
        super::irq::rule(&win(c.series(2, |i, s| {
            s.irq = Avail::Ok(IrqCounters {
                total: count(i, per_s),
                sources: vec![IrqSource {
                    label: "nvme0q1".into(),
                    count: count(i, per_s),
                }],
                ..Default::default()
            });
        })))
    };
    let r = storm(25_000.0);
    assert_eq!(r.level, Some(Info));
    assert!(
        matches!(&r.evidence[..], [Evidence::Irq { class: IrqClass::Storage, label, .. }] if label == "nvme0q1")
    );
    assert_eq!(storm(60_000.0).level, Some(Warning));
    assert!(storm(500.0).below_clear);
}

#[test]
fn net_rx_and_total_rates_raise_on_their_own() {
    let c = Clock::new();
    let net = super::irq::rule(&win(c.series(2, |i, s| {
        s.irq = Avail::Ok(IrqCounters {
            net_rx: count(i, 30_000.0),
            ..Default::default()
        })
    })));
    assert!(
        matches!(&net.evidence[..], [Evidence::Irq { class: IrqClass::Network, label, .. }] if label == "NET_RX")
    );
    let all = super::irq::rule(&win(c.series(2, |i, s| {
        s.irq = Avail::Ok(IrqCounters {
            total: count(i, 110_000.0),
            ..Default::default()
        })
    })));
    assert_eq!(all.level, Some(Warning));
}

#[test]
fn amdgpu_busy_warns_and_i915_is_worded_as_a_clock() {
    let c = Clock::new();
    let gpu = |driver, busy, cur| {
        super::gpu::rule(&win(c.series(2, |_, s| {
            s.gpu = Avail::Ok(GpuFacts {
                driver,
                busy_pct: busy,
                cur_mhz: cur,
                max_mhz: Some(1450),
            })
        })))
    };
    assert_eq!(
        gpu(GpuDriver::Amdgpu, Some(97.0), None).level,
        Some(Warning)
    );
    assert!(gpu(GpuDriver::Amdgpu, Some(40.0), None).below_clear);
    let clock = gpu(GpuDriver::I915, None, Some(1450));
    assert_eq!(clock.level, Some(Info));
    assert!(matches!(
        clock.evidence[..],
        [Evidence::Gpu { busy_pct: None, .. }]
    ));
    assert!(gpu(GpuDriver::I915, None, Some(300)).level.is_none());
    assert_eq!(gpu(GpuDriver::Xe, None, None), Raw::default());
}
