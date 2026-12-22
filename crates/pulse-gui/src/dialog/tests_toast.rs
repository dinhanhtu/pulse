//! FR-021: the result stays on screen long enough to read, then goes.

use eframe::egui::{self, Pos2};

use super::*;

fn frame(ctx: &egui::Context, d: &mut Dialog, time: f64) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(400.0, 400.0),
        )),
        time: Some(time),
        ..Default::default()
    };
    let out = ctx.run_ui(input, |ui| d.show(ui.ctx()));
    out.drop_without_applying_deltas();
}

#[test]
fn a_result_stays_for_six_seconds_and_then_goes() {
    let ctx = egui::Context::default();
    let mut d = Dialog::with_identity(false, 999_999, 1000);
    d.request(
        ActionKind::Signal(Sig::Term),
        &Subject {
            pid: 1,
            start_ticks: 1,
            uid: 1000,
            nice: 0,
            name: "init".into(),
        },
    );
    frame(&ctx, &mut d, 10.0);
    frame(&ctx, &mut d, 15.5);
    assert!(d.toast_text().is_some(), "still readable at 5.5 s");
    frame(&ctx, &mut d, 16.5);
    assert!(d.toast_text().is_none(), "gone after 6 s");
}
