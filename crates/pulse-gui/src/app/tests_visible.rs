use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use eframe::egui;

use super::visible::visible_set;
use super::*;
use crate::Config;
use pulse_core::VisibleSet;
use pulse_core::fold::{CardId, FoldState};

pub(super) fn with(cards: &[CardId]) -> FoldState {
    let mut f = FoldState::default();
    for c in cards {
        f.toggle_card(*c);
    }
    f
}

// BL-008 / TC-009: a window with every card folded asks the sampler for nothing optional.
#[test]
fn all_folded_needs_no_optional_section() {
    assert_eq!(
        visible_set(&FoldState::default(), false),
        VisibleSet::default()
    );
}

// BL-008: each section is read only while the card that shows it is open.
#[test]
fn an_open_card_enables_only_its_own_section() {
    let only = |id| visible_set(&with(&[id]), false);
    let none = VisibleSet::default();
    assert_eq!(
        only(CardId::Cpu),
        VisibleSet {
            cpu_detail: true,
            ..none
        }
    );
    assert_eq!(
        only(CardId::Disk),
        VisibleSet {
            disks_detail: true,
            ..none
        }
    );
    assert_eq!(
        only(CardId::Network),
        VisibleSet {
            net_detail: true,
            ..none
        }
    );
    assert_eq!(
        only(CardId::Processes),
        VisibleSet {
            processes: true,
            ..none
        }
    );
    assert_eq!(
        only(CardId::Why),
        VisibleSet {
            why_slow: true,
            ..none
        },
        "the diagnosis is read only while its card is open"
    );
    // Memory and the sensor cards have no detail read, so opening them costs nothing extra.
    for id in [
        CardId::Memory,
        CardId::Temperature,
        CardId::Battery,
        CardId::Gpu,
    ] {
        assert_eq!(only(id), none, "{id:?}");
    }
}

// BL-007 / TC-015: a minimised or covered window needs no optional section, however many are open.
#[test]
fn a_hidden_window_needs_nothing() {
    let all = with(&[
        CardId::Cpu,
        CardId::Disk,
        CardId::Network,
        CardId::Processes,
        CardId::Why,
    ]);
    assert_eq!(visible_set(&all, true), VisibleSet::default());
}

fn raw_hidden() -> egui::RawInput {
    let mut raw = egui::RawInput::default();
    let info = raw.viewports.entry(egui::ViewportId::ROOT).or_default();
    info.minimized = Some(true);
    info.occluded = Some(false);
    raw
}

pub(super) fn spawned(fold: FoldState) -> (egui::Context, PulseApp, Arc<AtomicUsize>) {
    let ctx = egui::Context::default();
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    ctx.set_request_repaint_callback(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
    });
    let cfg = Config {
        interval: Duration::from_millis(500),
        fold,
        ..Config::default()
    };
    (
        ctx.clone(),
        PulseApp::new(&ctx, cfg).expect("sampler starts"),
        hits,
    )
}

pub(super) fn settle(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

// TC-009 / BL-008 through the real sampler: the scan runs while the panel is open and stops when
// the window is hidden, then resumes on the next shown frame.
#[test]
fn hidden_window_stops_the_process_scan_and_showing_resumes_it() {
    let (ctx, mut app, _) = spawned(with(&[CardId::Processes]));
    ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
        .drop_without_applying_deltas();
    let until = Instant::now() + Duration::from_secs(5);
    while app.sampler.process_scans() == 0 && Instant::now() < until {
        settle(20);
    }
    assert!(app.sampler.process_scans() > 0, "an open panel is scanned");

    let _ = ctx.run_logic(&raw_hidden(), |c| app.sync_visibility(c));
    settle(700); // lets a cycle that already started finish
    let frozen = app.sampler.process_scans();
    settle(1300);
    assert_eq!(app.sampler.process_scans(), frozen, "no scan while hidden");

    ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
        .drop_without_applying_deltas();
    settle(1300);
    assert!(
        app.sampler.process_scans() > frozen,
        "showing the window resumes the scan"
    );
}

// Runs the pass eframe would run for each wake: logic only while hidden, a full frame otherwise.
// egui reports a repaint request only after the previous one was served, so wakes must be consumed.
fn pump(ctx: &egui::Context, app: &mut PulseApp, ms: u64, hidden: bool) {
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until {
        if hidden {
            let _ = ctx.run_logic(&raw_hidden(), |c| app.sync_visibility(c));
        } else {
            ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
                .drop_without_applying_deltas();
        }
        settle(50);
    }
}

// BL-007 / TC-015: once the window is known to be hidden, a sample no longer asks for a frame.
#[test]
fn hidden_window_gets_no_sample_wake() {
    let (ctx, mut app, hits) = spawned(FoldState::default());
    pump(&ctx, &mut app, 1300, true); // the first logic pass learns the window is hidden
    let before = hits.load(Ordering::SeqCst);
    pump(&ctx, &mut app, 1600, true);
    assert_eq!(
        hits.load(Ordering::SeqCst),
        before,
        "samples must not wake a hidden window"
    );

    pump(&ctx, &mut app, 1600, false);
    assert!(
        hits.load(Ordering::SeqCst) > before,
        "a shown window is woken again"
    );
}

// TC-014 / BL-007: with only the process panel open and nobody touching the window, a frame asks
// for nothing more; the next frame comes with the next sample, not from a timer.
#[test]
fn an_open_process_panel_requests_no_further_frame() {
    let (ctx, mut app) = super::tests::started(with(&[CardId::Processes]));
    assert_eq!(super::tests::frame_delay(&mut app, &ctx), Duration::MAX);
}
