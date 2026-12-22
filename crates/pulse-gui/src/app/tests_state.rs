//! FE-012 / TC-034: the window writes `ui.toml` when the user changes a setting, and not before.

use std::path::PathBuf;

use eframe::egui;
use pulse_core::fold::{CardId, FoldState};
use pulse_core::state::StateStore;

use super::PulseApp;
use crate::Config;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pulse-app-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn frame(ctx: &egui::Context, app: &mut PulseApp) {
    ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
        .drop_without_applying_deltas();
}

#[test]
fn a_change_is_saved_on_the_frame_it_happens_and_a_quiet_start_writes_nothing() {
    let d = dir("save");
    let p = d.join("pulse/ui.toml");
    let ctx = egui::Context::default();
    let cfg = Config {
        store: StateStore::new(Some(p.clone())),
        ..Config::default()
    };
    let mut app = PulseApp::new(&ctx, cfg).expect("sampler starts");
    frame(&ctx, &mut app);
    assert!(!p.exists(), "nothing changed, nothing is written");
    app.view.fold.toggle_theme();
    app.view.fold.toggle_card(CardId::Network);
    frame(&ctx, &mut app);
    let text = std::fs::read_to_string(&p).expect("saved");
    assert!(
        text.contains("theme = \"light\"") && text.contains("network"),
        "{text}"
    );
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_flag_theme_is_not_written_until_something_else_changes() {
    let d = dir("flag");
    let p = d.join("ui.toml");
    let ctx = egui::Context::default();
    let mut fold = FoldState::default();
    fold.toggle_theme();
    let cfg = Config {
        fold,
        store: StateStore::new(Some(p.clone())),
        ..Config::default()
    };
    let mut app = PulseApp::new(&ctx, cfg).expect("sampler starts");
    frame(&ctx, &mut app);
    assert!(!p.exists());
    std::fs::remove_dir_all(&d).ok();
}
