//! TC-037 (QA-005): the overview, drawn offscreen with egui-wgpu on lavapipe, is diffed against golden
//! PNGs; `PULSE_BLESS=1` rewrites them after an intended look change, and the actual frame is always
//! saved to `$TMPDIR/pulse-golden-actual/`.

use std::path::PathBuf;
use std::sync::Arc;

use pulse_core::diag::{Diagnosis, Evidence, Finding, FindingKind as K, Severity as S};
use pulse_core::fold::{CardId, FoldState, ThemeChoice};
use pulse_core::*;
use pulse_gui::offscreen::{image::Image, render_overview};
use pulse_scene::cards::cards;

const SIZE: (u32, u32) = (960, 360);
const PPP: f32 = 1.0;
/// A channel may drift by this much (rasteriser rounding) before a pixel counts as different.
const CHANNEL_TOLERANCE: u8 = 3;
/// A layout change moves whole cards; rounding noise touches well under this share of pixels.
const MAX_DIFFERING_SHARE: f64 = 0.002;

fn snapshot(i: usize) -> Snapshot {
    let t = i as f32 * 0.21;
    let td = f64::from(t);
    Snapshot {
        seq: i as u64 + 1,
        cpu: CpuSample {
            total_pct: 35.0 + 25.0 * t.sin() + 8.0 * (t * 3.1).cos(),
            per_core: vec![CoreSample::default(); 8],
            fresh: true,
        },
        mem: MemSample {
            total: 16 << 30,
            used: (6 << 30) + (i as u64) * (7 << 20),
            available: 8 << 30,
            ..Default::default()
        },
        disks: vec![DiskSample {
            dev: "nvme0n1".into(),
            read_bps: 4e6 * (1.0 + (td * 0.7).sin()),
            write_bps: 9e5 * (1.0 + (td * 1.9).cos()),
            fresh: true,
            ..Default::default()
        }],
        fs: vec![FsSample {
            mount: "/".into(),
            total: 1000,
            used: 640,
            avail: 360,
            ..Default::default()
        }],
        nets: vec![NetSample {
            iface: "wlan0".into(),
            rx_bps: 2.5e5 * (1.3 + (td * 0.5).sin()),
            tx_bps: 6e4 * (1.2 + (td * 1.3).cos()),
            up: true,
            fresh: true,
        }],
        ..Snapshot::default()
    }
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.png"))
}

fn check(theme: ThemeChoice, name: &str) {
    check_with(theme, name, SIZE, &[], None);
}

fn check_with(
    theme: ThemeChoice,
    name: &str,
    size: (u32, u32),
    open: &[CardId],
    diag: Option<Diagnosis>,
) {
    let mut hist = History::new(300);
    let mut last = Snapshot::default();
    for i in 0..300 {
        last = snapshot(i);
        hist.push_cycle(&last, false);
    }
    last.diag = diag.map(Arc::new);
    let mut fold = FoldState {
        theme,
        ..FoldState::default()
    };
    for &id in open {
        fold.toggle_card(id);
    }
    let models = cards(&last, &hist, &fold);
    let actual = render_overview(&models, &hist, theme, size, PPP).expect("offscreen render");
    let out = std::env::temp_dir().join("pulse-golden-actual");
    std::fs::create_dir_all(&out).unwrap();
    actual.write_png(&out.join(format!("{name}.png"))).unwrap();
    let path = golden_path(name);
    if std::env::var_os("PULSE_BLESS").is_some() {
        actual.write_png(&path).unwrap();
        return;
    }
    let golden = Image::read_png(&path).expect("golden exists (PULSE_BLESS=1 creates it)");
    let d = actual.diff(&golden, CHANNEL_TOLERANCE).unwrap();
    let share = d.differing as f64 / d.pixels as f64;
    assert!(
        share <= MAX_DIFFERING_SHARE,
        "{name}: {} of {} pixels differ (max channel delta {}); see {}/{name}.png",
        d.differing,
        d.pixels,
        d.max_channel,
        out.display()
    );
}

#[test]
fn overview_dark_matches_golden() {
    check(ThemeChoice::Dark, "dark");
}

#[test]
fn overview_light_matches_golden() {
    check(ThemeChoice::Light, "light");
}

// UI-006: an expanded card shows its detail rows (per-core CPU, per-device disk, per-interface).
#[test]
fn overview_expanded_dark_matches_golden() {
    check_with(
        ThemeChoice::Dark,
        "expanded",
        (960, 640),
        &[CardId::Cpu, CardId::Disk],
        None,
    );
}

fn finding(kind: K, severity: S, evidence: Vec<Evidence>) -> Finding {
    Finding {
        kind,
        severity,
        evidence,
        unit: None,
        process: None,
        raised_at_sample: 3,
    }
}

// FR-027: the open "Why slow?" card with all three severities, so the severity words, their two
// colours and the dim note rows are held to a picture in both themes.
#[test]
fn the_open_why_card_matches_its_golden_in_both_themes() {
    let mut mem = finding(
        K::MemoryPressure,
        S::Warning,
        vec![Evidence::Psi {
            some10: 38.0,
            full10: Some(12.0),
        }],
    );
    mem.process = Some("worker".into());
    let d = Diagnosis {
        ready: true,
        samples: 6,
        step_secs: Some(2.0),
        findings: vec![
            finding(
                K::ThermalThrottle,
                S::Critical,
                vec![Evidence::Throttle {
                    events: 14,
                    ms_per_10s: 900.0,
                }],
            ),
            mem,
            finding(K::InterruptLoad, S::Info, vec![]),
        ],
        ..Diagnosis::default()
    };
    for (theme, name) in [
        (ThemeChoice::Dark, "why-dark"),
        (ThemeChoice::Light, "why-light"),
    ] {
        check_with(theme, name, (960, 640), &[CardId::Why], Some(d.clone()));
    }
}

// A real regression must be caught: the two themes cannot satisfy each other's golden.
#[test]
fn themes_are_told_apart() {
    let (d, l) = (
        Image::read_png(&golden_path("dark")),
        Image::read_png(&golden_path("light")),
    );
    if let (Ok(d), Ok(l)) = (d, l) {
        let diff = d.diff(&l, CHANNEL_TOLERANCE).unwrap();
        assert!(diff.differing as f64 / diff.pixels as f64 > 0.5);
    }
}
