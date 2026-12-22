use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use eframe::egui;

use super::*;
use crate::Config;
use pulse_core::fold::{CardId, FoldState};

fn wait_for(hits: &AtomicUsize, n: usize) {
    let until = Instant::now() + Duration::from_secs(5);
    while hits.load(Ordering::SeqCst) < n && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
}

// TC-001 step 3: values arrive on their own, so the app must ask egui for a frame per sample.
#[test]
fn every_sample_asks_for_a_repaint() {
    let ctx = egui::Context::default();
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    ctx.set_request_repaint_callback(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
    });
    let cfg = Config {
        interval: Duration::from_millis(500),
        ..Config::default()
    };
    let mut app = PulseApp::new(&ctx, cfg).expect("sampler starts");
    // egui only calls back when a request is sooner than the pending one, so each wake is
    // consumed by running the frame it asked for, as the real loop does.
    for n in 1..=2 {
        wait_for(&hits, n);
        assert!(
            hits.load(Ordering::SeqCst) >= n,
            "sample {n} must wake the ui"
        );
        ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
            .drop_without_applying_deltas();
    }
}

// UI-001: the first frames show a card for the resources this host has; CPU and memory always exist.
#[test]
fn first_frame_shows_cpu_and_memory_cards() {
    let ctx = egui::Context::default();
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    ctx.set_request_repaint_callback(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
    });
    let mut app = PulseApp::new(&ctx, Config::default()).expect("sampler starts");
    wait_for(&hits, 1);
    let out = ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui));
    out.drop_without_applying_deltas();
    let titles: Vec<_> = app.titles().collect();
    assert!(
        titles.contains(&"CPU") && titles.contains(&"Memory"),
        "{titles:?}"
    );
}

pub(super) fn frame_delay(app: &mut PulseApp, ctx: &egui::Context) -> Duration {
    // A fresh context asks for follow-up frames while fonts and layout settle; measure after them.
    for _ in 0..3 {
        ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
            .drop_without_applying_deltas();
    }
    // The slide lasts 350 ms from the sample; a slow first frame (font setup in a debug build on
    // a busy host) would otherwise let it run out before the measured frame.
    app.glide.on_sample(Instant::now());
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui));
    out.textures_delta.clear();
    out.viewport_output[&egui::ViewportId::ROOT].repaint_delay
}

pub(super) fn started(fold: FoldState) -> (egui::Context, PulseApp) {
    let ctx = egui::Context::default();
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    ctx.set_request_repaint_callback(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
    });
    // The longest interval leaves one sample, then silence, for the frame being measured.
    let cfg = Config {
        interval: Duration::from_secs(5),
        fold,
        ..Config::default()
    };
    let app = PulseApp::new(&ctx, cfg).expect("sampler starts");
    wait_for(&hits, 1);
    (ctx, app)
}

// UI-002 / TC-013: folded cards have no glide, so a frame asks for nothing more (idle budget).
#[test]
fn folded_cards_request_no_further_frame() {
    let (ctx, mut app) = started(FoldState::default());
    assert_eq!(frame_delay(&mut app, &ctx), Duration::MAX);
}

// UI-002 / TC-013: an expanded chart slides between samples and asks for frames until it lands.
#[test]
fn expanded_card_requests_frames_while_sliding() {
    let mut fold = FoldState::default();
    fold.toggle_card(CardId::Cpu);
    let (ctx, mut app) = started(fold);
    assert_eq!(frame_delay(&mut app, &ctx), Duration::ZERO);
}

// FR-025: the open Why card has no chart, so it must not keep the window repainting through the
// slide that only a chart needs (an idle run with the card open once cost 4% of a core).
#[test]
fn an_open_card_without_a_chart_requests_no_further_frame() {
    let mut fold = FoldState::default();
    fold.toggle_card(CardId::Why);
    let (ctx, mut app) = started(fold);
    assert_eq!(frame_delay(&mut app, &ctx), Duration::MAX);
}

// The user's reduce-motion setting turns the slide off entirely.
#[test]
fn reduce_motion_requests_no_further_frame() {
    let mut fold = FoldState {
        reduce_motion: true,
        ..FoldState::default()
    };
    fold.toggle_card(CardId::Cpu);
    let (ctx, mut app) = started(fold);
    assert_eq!(frame_delay(&mut app, &ctx), Duration::MAX);
}

// FR-023: the flag from the command line reaches the window's dialog.
#[test]
fn read_only_reaches_the_window_and_its_dialog() {
    let ctx = egui::Context::default();
    let on = Config {
        read_only: true,
        ..Config::default()
    };
    let app = PulseApp::new(&ctx, on).expect("sampler starts");
    assert!(!app.view.dialog.enabled());
    let app = PulseApp::new(&ctx, Config::default()).expect("sampler starts");
    assert!(app.view.dialog.enabled());
}
