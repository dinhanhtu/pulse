//! Palette to egui: colours, spacing and the embedded UI font. Every colour in the window comes
//! through `color`, so a theme change cannot leave a hard-coded surface behind (UI-012).

use eframe::egui::{
    self, Color32, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme, ThemePreference,
    Visuals,
};
use pulse_core::fold::ThemeChoice;
use pulse_core::theme::{Rgba, palette};

#[cfg(test)]
mod tests;

pub fn color(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.0, c.1, c.2, c.3)
}

pub fn visuals(theme: ThemeChoice) -> Visuals {
    let p = palette(theme);
    let mut v = match theme {
        ThemeChoice::Dark => Visuals::dark(),
        ThemeChoice::Light => Visuals::light(),
    };
    let (bg, card, hover) = (color(p.bg), color(p.card), color(p.card_hover));
    let (text, dim, focus) = (color(p.text), color(p.text_dim), color(p.focus));
    v.panel_fill = bg;
    v.window_fill = card;
    v.extreme_bg_color = bg;
    v.faint_bg_color = card;
    v.hyperlink_color = focus;
    v.warn_fg_color = color(p.danger);
    v.error_fg_color = color(p.danger);
    v.selection.bg_fill = focus.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, focus);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = card;
    w.noninteractive.weak_bg_fill = card;
    w.noninteractive.fg_stroke = Stroke::new(1.0, text);
    w.noninteractive.bg_stroke = Stroke::NONE;
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.fg_stroke = Stroke::new(1.0, text);
        s.bg_stroke = Stroke::NONE;
    }
    w.inactive.bg_fill = card;
    w.inactive.weak_bg_fill = card;
    for s in [&mut w.hovered, &mut w.active, &mut w.open] {
        s.bg_fill = hover;
        s.weak_bg_fill = hover;
    }
    w.hovered.bg_stroke = Stroke::new(1.0, dim);
    v
}

/// The embedded Ubuntu-Light that ships with egui, plus Hack as a glyph fallback for the arrows
/// and degree sign the cards print. Nothing is looked up on the host (TC-038).
pub fn fonts() -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let fallback = defs.families[&FontFamily::Monospace]
        .iter()
        .find(|n| n.starts_with("Hack"))
        .cloned();
    if let Some(name) = fallback {
        defs.families
            .entry(FontFamily::Proportional)
            .or_default()
            .push(name);
    }
    defs
}

pub fn apply(ctx: &egui::Context, theme: ThemeChoice) {
    ctx.set_fonts(fonts());
    ctx.set_visuals_of(Theme::Dark, visuals(ThemeChoice::Dark));
    ctx.set_visuals_of(Theme::Light, visuals(ThemeChoice::Light));
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.window_margin = egui::Margin::same(14);
        s.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(20.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(15.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(12.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(13.0, FontFamily::Monospace),
            ),
        ]
        .into();
    });
    set_theme(ctx, theme);
}

pub fn set_theme(ctx: &egui::Context, theme: ThemeChoice) {
    ctx.set_theme(match theme {
        ThemeChoice::Dark => ThemePreference::Dark,
        ThemeChoice::Light => ThemePreference::Light,
    });
}
