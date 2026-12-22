//! QA-021 / TC-033: the process names are painted in the theme's text colour. They were laid out
//! in a fixed white, which vanished on the light theme's white card.

use eframe::egui::Color32;
use pulse_core::fold::ThemeChoice;
use pulse_core::theme::{Token, palette};

use super::tests_rig::Rig;
use crate::style::color;

fn names_in(theme: ThemeChoice) -> (Vec<(String, Color32)>, Color32) {
    let mut r = Rig::new(true);
    r.view.fold.theme = theme;
    r.flat();
    r.frame(vec![]);
    let names: Vec<_> = r
        .inks
        .iter()
        .filter(|(t, _)| {
            ["nginx", "firefox", "sshd"]
                .iter()
                .any(|n| t.starts_with(n))
        })
        .cloned()
        .collect();
    (names, color(palette(theme).get(Token::Text)))
}

#[test]
fn row_names_use_the_text_colour_of_the_theme_in_both_themes() {
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        let (names, text) = names_in(theme);
        assert!(names.len() >= 3, "{theme:?}: {names:?}");
        for (name, ink) in names {
            assert_eq!(ink, text, "{theme:?}: {name}");
        }
    }
}
