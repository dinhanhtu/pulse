//! The shared Quit keys close the window (it has no title bar under every compositor).

use eframe::egui::{self, Event, Key as EKey, Modifiers};

use super::tests::Rig;

#[test]
fn q_and_ctrl_c_ask_the_window_to_close() {
    for event in [
        Event::Text("q".into()),
        Event::Key {
            key: EKey::C,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        },
    ] {
        let mut r = Rig::new();
        let input = egui::RawInput {
            events: vec![event],
            ..Default::default()
        };
        let (view, models) = (&mut r.view, &r.models);
        let out = r.ctx.run_ui(input, |ui| {
            view.handle_keys(ui.ctx(), models);
        });
        let cmds = &out.viewport_output[&egui::ViewportId::ROOT].commands;
        assert!(cmds.contains(&egui::ViewportCommand::Close), "{cmds:?}");
        out.drop_without_applying_deltas();
    }
}
