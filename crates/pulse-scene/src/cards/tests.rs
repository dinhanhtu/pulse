use pulse_core::fold::{CardId, FoldState};
use pulse_core::*;

use super::*;

pub(super) fn snap() -> Snapshot {
    Snapshot {
        seq: 1,
        cpu: CpuSample {
            total_pct: 42.4,
            per_core: vec![
                CoreSample {
                    pct: 10.0,
                    freq_khz: Some(2_400_000),
                },
                CoreSample::default(),
            ],
            fresh: true,
        },
        mem: MemSample {
            total: 8 << 30,
            used: 2 << 30,
            available: 6 << 30,
            ..Default::default()
        },
        disks: vec![DiskSample {
            dev: "nvme0n1".into(),
            read_bps: 2048.0,
            fresh: true,
            ..Default::default()
        }],
        fs: vec![FsSample {
            mount: "/".into(),
            total: 100,
            used: 85,
            avail: 15,
            ..Default::default()
        }],
        nets: vec![
            NetSample {
                iface: "lo".into(),
                rx_bps: 9e9,
                up: true,
                fresh: true,
                ..Default::default()
            },
            NetSample {
                iface: "wlan0".into(),
                rx_bps: 1024.0,
                tx_bps: 512.0,
                up: true,
                fresh: true,
            },
        ],
        ..Snapshot::default()
    }
}

pub(super) fn hist(s: &Snapshot) -> History {
    let mut h = History::new(300);
    h.push_cycle(s, false);
    h
}

fn ids(c: &[CardModel]) -> Vec<CardId> {
    c.iter().map(|c| c.id).collect()
}

#[test]
fn tc001_four_default_cards_with_values_and_charts() {
    let s = snap();
    let c = cards(&s, &hist(&s), &FoldState::default());
    assert_eq!(
        ids(&c),
        [
            CardId::Cpu,
            CardId::Memory,
            CardId::Disk,
            CardId::Network,
            CardId::Why
        ]
    );
    assert_eq!(
        (c[0].value.as_str(), c[0].subtitle.as_str()),
        ("42%", "2 cores")
    );
    assert_eq!(c[1].value, "2.0 GiB");
    assert_eq!(c[2].subtitle, "/ 85% full");
    assert!(c.iter().all(|c| !c.expanded && c.detail.is_empty()));
    assert!(c[..4].iter().all(|c| c.chart.is_some()), "Why has no chart");
}

#[test]
fn tc002_absent_resources_make_no_card() {
    let s = snap();
    let c = cards(&s, &hist(&s), &FoldState::default());
    assert!(
        !ids(&c)
            .iter()
            .any(|i| matches!(i, CardId::Temperature | CardId::Battery | CardId::Gpu))
    );
    let mut s = snap();
    s.temps = vec![TempSample {
        label: "cpu".into(),
        celsius: 61.0,
    }];
    s.battery = Some(BatterySample {
        pct: 80.0,
        charging: true,
        watts: None,
        eta_min: Some(75),
        ..Default::default()
    });
    s.gpu = Some(GpuSample {
        util_pct: 3.0,
        ..Default::default()
    });
    let c = cards(&s, &hist(&s), &FoldState::default());
    assert_eq!(c.len(), 8);
    assert_eq!(c[4].value, "61\u{b0}C");
    assert_eq!(c[5].subtitle, "charging \u{b7} 1h 15m left");
}

#[test]
fn loopback_only_counts_when_it_is_the_only_interface() {
    let s = snap();
    let c = cards(&s, &hist(&s), &FoldState::default());
    assert_eq!(c[3].subtitle, "wlan0");
    assert_eq!(c[3].value, "\u{2193} 1.0 KiB/s  \u{2191} 512 B/s");
    let mut s = snap();
    s.nets.remove(1);
    assert_eq!(
        cards(&s, &hist(&s), &FoldState::default())[3].subtitle,
        "lo"
    );
    s.nets.clear();
    assert!(!ids(&cards(&s, &hist(&s), &FoldState::default())).contains(&CardId::Network));
}

#[test]
fn detail_exists_only_for_expanded_cards() {
    let s = snap();
    let mut fold = FoldState::default();
    fold.toggle_card(CardId::Cpu);
    let c = cards(&s, &hist(&s), &fold);
    assert!(c[0].expanded && !c[1].expanded);
    assert_eq!(c[0].detail.len(), 3);
    assert_eq!(c[0].detail[0].label, "Average clock");
    assert_eq!(c[0].detail[0].value, "2.4 GHz");
    assert_eq!(c[0].detail[1].label, "Core 0");
    assert_eq!(c[0].detail[1].value, "10%  2.4 GHz");
    assert!(c[1].detail.is_empty());
}

#[test]
fn no_chart_until_the_series_has_a_value() {
    let s = snap();
    let c = cards(&s, &History::new(300), &FoldState::default());
    assert!(c.iter().all(|c| c.chart.is_none()));
}
