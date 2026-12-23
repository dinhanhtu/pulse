//! QA-012 / TC-027 / SC-009: the window and the terminal draw the same cards from the same
//! render model (window and terminal half; the source half is parity_source.rs).
#![cfg(all(feature = "gui", feature = "tui"))]

use pulse_core::fold::{FoldState, ThemeChoice};
use pulse_core::theme::{Token, palette};
use pulse_core::*;
use pulse_scene::cards::cards;

mod parity_rig;
use parity_rig::{terminal_texts, window_texts};

fn fixture() -> (Snapshot, History) {
    let snap = Snapshot {
        seq: 3,
        cpu: CpuSample {
            total_pct: 42.4,
            per_core: vec![CoreSample::default(); 4],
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
        nets: vec![NetSample {
            iface: "wlan0".into(),
            rx_bps: 1024.0,
            tx_bps: 512.0,
            up: true,
            fresh: true,
        }],
        temps: vec![TempSample {
            label: "cpu".into(),
            celsius: 61.0,
        }],
        battery: Some(BatterySample {
            pct: 80.0,
            charging: true,
            watts: None,
            eta_min: Some(75),
            ..Default::default()
        }),
        gpu: Some(GpuSample {
            util_pct: 3.0,
            ..Default::default()
        }),
        ..Snapshot::default()
    };
    let mut h = History::new(300);
    for _ in 0..3 {
        h.push_cycle(&snap, false);
    }
    (snap, h)
}

#[test]
fn both_front_ends_show_the_same_cards_values_and_colours() {
    let (snap, hist) = fixture();
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        let models = cards(&snap, &hist, &FoldState::default());
        assert_eq!(
            models.len(),
            8,
            "every card of the fixture, the Why card too"
        );
        let pal = palette(theme);
        let (win, term) = (
            window_texts(&models, &hist, theme, false),
            terminal_texts(&models, theme, false),
        );
        let tok = |t| {
            let c = pal.get(t);
            [c.0, c.1, c.2]
        };
        for m in &models {
            for (text, token) in [(&m.title, Token::TextDim), (&m.value, Token::Text)] {
                for (who, seen) in [("window", &win), ("terminal", &term)] {
                    assert!(
                        seen.contains(&(text.clone(), tok(token))),
                        "{who} {theme:?}: {text:?} in {token:?}"
                    );
                }
            }
        }
        let order = |seen: &[(String, [u8; 3])]| {
            let titles: Vec<&str> = models.iter().map(|m| m.title.as_str()).collect();
            seen.iter()
                .filter(|(t, _)| titles.contains(&t.as_str()))
                .map(|(t, _)| t.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(order(&win), order(&term), "card order");
    }
}
