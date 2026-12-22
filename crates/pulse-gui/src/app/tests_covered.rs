use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use eframe::egui;

use super::PulseApp;
use super::tests_visible::{settle, spawned, with};
use pulse_core::VisibleSet;
use pulse_core::fold::{CardId, FoldState};

fn logic_pass(ctx: &egui::Context, app: &mut PulseApp) {
    let _ = ctx.run_logic(&egui::RawInput::default(), |c| app.sync_visibility(c));
}

// BL-008 / TC-015 on a compositor that withholds frame callbacks from a covered window instead of
// reporting it occluded (cage, and Hyprland [INFERENCE]): eframe then runs only `logic` per
// sample. Several logic passes in a row with no frame between them mean nothing is shown.
#[test]
fn logic_passes_with_no_frame_between_them_mean_covered() {
    let (ctx, mut app, _) = spawned(with(&[CardId::Processes]));
    ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
        .drop_without_applying_deltas();
    assert!(app.visible.processes);
    for _ in 0..3 {
        logic_pass(&ctx, &mut app);
    }
    assert_eq!(
        app.visible,
        VisibleSet::default(),
        "covered: nothing optional is read"
    );

    ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
        .drop_without_applying_deltas();
    assert!(
        app.visible.processes,
        "the next frame shows the panel again"
    );
}

// A frame between passes proves the window is shown, so ordinary logic-before-ui never trips it.
#[test]
fn a_frame_after_each_logic_pass_is_never_covered() {
    let (ctx, mut app, _) = spawned(with(&[CardId::Processes]));
    for _ in 0..6 {
        logic_pass(&ctx, &mut app);
        assert!(app.visible.processes, "logic after a frame is not covered");
        ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
            .drop_without_applying_deltas();
        assert!(app.visible.processes);
    }
}

// An inferred cover is a guess, so the wake stays: it is what repaints the window after uncover.
#[test]
fn a_covered_window_still_gets_its_sample_wake() {
    let (ctx, mut app, hits) = spawned(FoldState::default());
    for _ in 0..4 {
        logic_pass(&ctx, &mut app);
    }
    let before = hits.load(Ordering::SeqCst);
    let until = Instant::now() + Duration::from_millis(1800);
    while Instant::now() < until {
        logic_pass(&ctx, &mut app);
        settle(50);
    }
    assert!(hits.load(Ordering::SeqCst) > before);
}
