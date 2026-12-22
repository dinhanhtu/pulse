//! FE-012 / TC-034 step 1: `t` flips the theme and the window follows at once.

use eframe::egui::{self, Event};
use pulse_core::fold::ThemeChoice;

use super::tests::Rig;

#[test]
fn t_toggles_the_theme_and_the_egui_context_follows() {
    let mut r = Rig::new();
    let run = |r: &mut Rig| {
        let input = egui::RawInput {
            events: vec![Event::Text("t".into())],
            ..Default::default()
        };
        let (view, models) = (&mut r.view, &r.models);
        let mut changed = false;
        r.ctx
            .run_ui(input, |ui| changed = view.handle_keys(ui.ctx(), models))
            .drop_without_applying_deltas();
        changed
    };
    assert!(run(&mut r), "the card models are rebuilt for the new theme");
    assert_eq!(r.view.fold.theme, ThemeChoice::Light);
    assert_eq!(
        r.ctx.options(|o| o.theme_preference),
        egui::ThemePreference::Light
    );
    run(&mut r);
    assert_eq!(r.view.fold.theme, ThemeChoice::Dark);
    assert_eq!(
        r.ctx.options(|o| o.theme_preference),
        egui::ThemePreference::Dark
    );
}
