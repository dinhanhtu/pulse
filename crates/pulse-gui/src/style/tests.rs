use eframe::egui::{self, Color32, FontFamily, FontId};
use pulse_core::theme::{DARK, LIGHT, Rgba, Token};

use super::*;

fn lin(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.039_28 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(c: Color32) -> f32 {
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[test]
fn palette_tokens_map_to_the_same_bytes() {
    let c = color(Rgba(0x1c, 0x20, 0x27, 0xff));
    assert_eq!(c, Color32::from_rgb(0x1c, 0x20, 0x27));
    let half = color(Rgba(10, 20, 30, 128));
    assert_eq!(half, Color32::from_rgba_unmultiplied(10, 20, 30, 128));
}

// UI-012 / TC-001: the theme drives every surface, not just the window background.
#[test]
fn each_theme_paints_its_own_surfaces() {
    for (theme, p, dark) in [
        (ThemeChoice::Dark, DARK, true),
        (ThemeChoice::Light, LIGHT, false),
    ] {
        let v = visuals(theme);
        assert_eq!(v.dark_mode, dark);
        assert_eq!(v.panel_fill, color(p.bg));
        assert_eq!(v.window_fill, color(p.card));
        assert_eq!(v.extreme_bg_color, color(p.bg));
        assert_eq!(v.widgets.noninteractive.fg_stroke.color, color(p.text));
        assert_eq!(v.widgets.hovered.bg_fill, color(p.card_hover));
    }
}

// UI-012: text contrast at least 4.5:1 on every surface it is drawn on, in both themes.
#[test]
fn text_meets_contrast_on_every_surface() {
    for p in [DARK, LIGHT] {
        for fg in [Token::Text, Token::TextDim, Token::Danger] {
            for bg in [Token::Bg, Token::Card, Token::CardHover] {
                let r = contrast(color(p.get(fg)), color(p.get(bg)));
                assert!(r >= 4.5, "{fg:?} on {bg:?}: {r:.2}");
            }
        }
    }
}

#[test]
fn widget_text_keeps_contrast_on_the_panel() {
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        let v = visuals(theme);
        for fg in [v.widgets.noninteractive.fg_stroke.color, v.hyperlink_color] {
            assert!(contrast(fg, v.panel_fill) >= 4.5, "{theme:?}");
        }
    }
}

// TC-038: the font is embedded (no system lookup) and covers what the cards print.
#[test]
fn embedded_font_is_first_and_covers_card_glyphs() {
    let defs = fonts();
    let first = &defs.families[&FontFamily::Proportional][0];
    let bytes: &[u8] = (*defs.font_data[first].font).as_ref();
    assert!(bytes.len() > 10_000, "font bytes are compiled in");
    let ctx = egui::Context::default();
    ctx.set_fonts(defs);
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .drop_without_applying_deltas();
    let covered = ctx.fonts_mut(|f| {
        f.has_glyphs(
            &FontId::new(14.0, FontFamily::Proportional),
            "\u{2193}\u{2191}\u{b0}C\u{b7}\u{2014}",
        )
    });
    assert!(
        covered,
        "arrows, degree, dot and dash must not fall back to a missing-glyph box"
    );
}

// TC-038: layout in points does not drift between 1.0, 1.5 and 2.0 scale.
#[test]
fn text_width_is_stable_across_scales() {
    let mut widths = Vec::new();
    for ppp in [1.0_f32, 1.5, 2.0] {
        let ctx = egui::Context::default();
        apply(&ctx, ThemeChoice::Dark);
        ctx.set_pixels_per_point(ppp);
        let mut w = 0.0;
        for _ in 0..2 {
            ctx.run_ui(egui::RawInput::default(), |ui| {
                w = ui.label("Memory 16.9 GiB").rect.width();
            })
            .drop_without_applying_deltas();
        }
        widths.push(w);
    }
    for w in &widths {
        assert!((w - widths[0]).abs() / widths[0] < 0.03, "{widths:?}");
    }
}

#[test]
fn spacing_is_generous_and_text_sizes_ordered() {
    let ctx = egui::Context::default();
    apply(&ctx, ThemeChoice::Light);
    let s = ctx.global_style();
    assert!(s.spacing.item_spacing.y >= 6.0);
    let size = |t| s.text_styles[&t].size;
    assert!(size(egui::TextStyle::Heading) > size(egui::TextStyle::Body));
    assert!(size(egui::TextStyle::Body) > size(egui::TextStyle::Small));
}
