//! FR-027: the severity word is coloured by its token, a sentence longer than the card ends in an
//! ellipsis, and neither depends on which front end draws it.

use eframe::egui::Shape;
use pulse_core::fold::CardId;
use pulse_core::theme::{DARK, Token};
use pulse_scene::model::{CardModel, DetailRow};

use super::tests_expand::Rig;
use crate::style::color;

fn why(rows: Vec<DetailRow>) -> CardModel {
    CardModel {
        id: CardId::Why,
        title: "Why slow?".into(),
        value: "Slow: memory".into(),
        subtitle: String::new(),
        accent: Token::Warn,
        chart: None,
        detail: rows,
        expanded: true,
    }
}

fn row(label: &str, value: &str, tone: Option<Token>) -> DetailRow {
    DetailRow {
        label: label.into(),
        value: value.into(),
        chart: None,
        tone,
    }
}

fn galley_of(shapes: &[Shape], text: &str) -> std::sync::Arc<eframe::egui::Galley> {
    shapes
        .iter()
        .find_map(|s| match s {
            Shape::Text(t) if t.galley.text() == text => Some(t.galley.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text:?} was not drawn"))
}

#[test]
fn a_severity_word_takes_its_token_colour_and_a_plain_value_does_not() {
    let mut rig = Rig::new(true);
    let m = why(vec![
        row("Memory", "Slow", Some(Token::Warn)),
        row("CPU", "Note", None),
    ]);
    let shapes = rig.frame(1.0, &[m]);
    let colour = |t| galley_of(&shapes, t).job.sections[0].format.color;
    assert_eq!(colour("Slow"), color(DARK.warn));
    assert_eq!(colour("Note"), color(DARK.text));
}

#[test]
fn a_note_longer_than_the_card_is_cut_with_an_ellipsis_on_one_line() {
    let long =
        "Programs are waiting for memory and this sentence is far too long to fit on one line";
    let mut rig = Rig::new(true);
    let shapes = rig.frame(1.0, &[why(vec![row(long, "", None)])]);
    // The galley keeps the whole text; what is cut is in its glyphs.
    let g = galley_of(&shapes, long);
    assert_eq!(g.rows.len(), 1);
    let drawn: String = g.rows[0].glyphs.iter().map(|g| g.chr).collect();
    assert!(
        drawn.starts_with("Programs are") && drawn.ends_with('\u{2026}'),
        "{drawn:?}"
    );
    assert!(
        g.size().x <= 420.0,
        "wider than the test window: {}",
        g.size().x
    );
}
