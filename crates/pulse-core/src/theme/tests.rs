use super::*;

#[test]
fn contrast_matches_the_wcag_reference_values() {
    let (black, white) = (rgb(0), rgb(0xffffff));
    assert!((black.contrast(white) - 21.0).abs() < 1e-9);
    assert!((white.contrast(white) - 1.0).abs() < 1e-9);
}

#[test]
fn text_is_legible_on_background_and_card_in_both_themes() {
    // TC-034 / UI-012: >= 4.5:1; dim text and chart accents are held to the same bar on
    // the card (accents carry values as text in the card header).
    for (name, p) in [("dark", &DARK), ("light", &LIGHT)] {
        for fg in [Token::Text, Token::TextDim] {
            for bg in [Token::Bg, Token::Card] {
                let c = p.get(fg).contrast(p.get(bg));
                assert!(c >= 4.5, "{name} {fg:?} on {bg:?}: {c:.2}");
            }
        }
        for a in &Token::ALL[5..] {
            let c = p.get(*a).contrast(p.card);
            assert!(c >= 3.0, "{name} {a:?} on card: {c:.2}");
        }
    }
}

#[test]
fn palette_selects_by_theme() {
    assert_eq!(palette(ThemeChoice::Dark).bg, DARK.bg);
    assert_ne!(palette(ThemeChoice::Light).bg, DARK.bg);
}

#[test]
fn severity_colours_meet_three_to_one_on_the_card_and_its_hover_in_both_themes() {
    // TC-025 / FR-027: the card body is the only place Warn and Crit are used as text, and they
    // are tied to a severity word, so they are held to the same 3:1 floor as every accent.
    assert!(Token::ALL.contains(&Token::Warn) && Token::ALL.contains(&Token::Crit));
    for (name, p) in [("dark", &DARK), ("light", &LIGHT)] {
        assert_ne!(p.warn, p.crit, "{name}: two severities need two colours");
        for t in [Token::Warn, Token::Crit] {
            for bg in [Token::Card, Token::CardHover] {
                let c = p.get(t).contrast(p.get(bg));
                assert!(c >= 3.0, "{name} {t:?} on {bg:?}: {c:.2}");
            }
        }
    }
}
