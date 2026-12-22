use super::*;
use crate::snapshot::{CoreSample, CpuSample, NetSample};
fn snap(seq: u64, cpu: f32, nets: &[&str]) -> Snapshot {
    Snapshot {
        seq,
        cpu: CpuSample {
            total_pct: cpu,
            per_core: vec![CoreSample {
                pct: cpu,
                freq_khz: None,
            }],
            fresh: true,
        },
        nets: nets
            .iter()
            .map(|n| NetSample {
                iface: (*n).into(),
                rx_bps: 1.0,
                fresh: true,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

#[test]
fn ring_keeps_newest_cap_and_never_grows() {
    // TC-007 / DATA-001: 305 pushes into a 300 ring drop the oldest five.
    let mut h = History::new(300);
    for i in 0..305 {
        h.push_cycle(&snap(i, i as f32 % 100.0, &[]), false);
    }
    let s = h.series(&SeriesId::CpuTotal);
    assert_eq!((s.len(), s.cap()), (300, 300));
    assert_eq!(s.get(0).unwrap().seq, 5);
    assert_eq!(s.last().unwrap().seq, 304);
    assert_eq!(s.allocated(), 300, "ring must not reallocate");
}

#[test]
fn suspend_gap_is_a_none_entry_before_the_new_sample() {
    // DATA-002: the gap is stored, and the chart outline can split on it.
    let mut h = History::new(300);
    h.push_cycle(&snap(0, 10.0, &[]), false);
    h.push_cycle(&snap(1, 20.0, &[]), true);
    let v: Vec<_> = h
        .series(&SeriesId::CpuTotal)
        .iter()
        .map(|e| e.value)
        .collect();
    assert_eq!(v, [Some(10.0), None, Some(20.0)]);
}

#[test]
fn vanished_device_series_is_dropped_after_one_window() {
    let mut h = History::new(3);
    h.push_cycle(&snap(0, 1.0, &["wlan0"]), false);
    assert!(h.ids().any(|i| *i == SeriesId::NetRx("wlan0".into())));
    for i in 1..3 {
        h.push_cycle(&snap(i, 1.0, &[]), false);
    }
    assert!(
        h.ids().any(|i| *i == SeriesId::NetRx("wlan0".into())),
        "still inside the window"
    );
    h.push_cycle(&snap(3, 1.0, &[]), false);
    assert!(!h.ids().any(|i| *i == SeriesId::NetRx("wlan0".into())));
    assert!(
        h.series(&SeriesId::NetRx("wlan0".into())).is_empty(),
        "unknown id reads empty"
    );
}
