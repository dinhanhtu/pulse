//! TC-038 / EC9: the expand curve is a function of elapsed wall-clock time, so a 30, 60, 144 or
//! 240 Hz display sees the same value at the same instant and ends at the same instant.

use eframe::egui;
use pulse_core::fold::CardId;

use super::*;

#[test]
fn every_frame_shows_the_curve_value_of_its_own_time_at_any_refresh_rate() {
    for hz in [30.0_f64, 60.0, 144.0, 240.0] {
        let ctx = egui::Context::default();
        let at = |t: f64, target: bool| {
            let input = egui::RawInput {
                time: Some(t),
                ..Default::default()
            };
            let mut v = 0.0;
            ctx.run_ui(input, |_| v = openness(&ctx, CardId::Cpu, target, false))
                .drop_without_applying_deltas();
            v
        };
        let t0 = 50.0;
        at(t0, false);
        at(t0, true); // the toggle happens at t0
        let frames = (0.5 * hz) as u32;
        for k in 1..=frames {
            let elapsed = f64::from(k) / hz;
            let want = easing::cubic_in_out((elapsed / f64::from(EXPAND_SECS)).min(1.0) as f32);
            let got = at(t0 + elapsed, true);
            assert!(
                (got - want).abs() < 2e-3,
                "{hz} Hz, {:.0} ms: {got} vs {want}",
                elapsed * 1e3
            );
        }
        assert_eq!(at(t0 + 0.5, true), 1.0, "{hz} Hz: done by 500 ms");
    }
}
