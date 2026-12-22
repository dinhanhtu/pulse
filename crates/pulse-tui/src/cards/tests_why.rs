use pulse_core::SeriesId;
use pulse_scene::model::{CardModel, ChartSpec, DetailRow, ScaleMode};
use pulse_scene::{CardId, ThemeChoice, Token, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as TuiRect;
use ratatui::style::Color;

use super::detail::WHY_DETAIL_MAX;
use super::{card_height, paint};
use crate::layout::{CARD_H, Want, plan};

// A card with no chart has no chart rows to step over: its text starts under the value.
const TOP: u16 = 2;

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

fn drawn(m: CardModel) -> (Buffer, crate::layout::Slot) {
    let l = plan(80, 40, &[card_height(&m)], Want::default());
    let mut buf = Buffer::empty(TuiRect::new(0, 0, 80, 40));
    paint(&mut buf, &l.slots, &[m], palette(ThemeChoice::Dark), false);
    (buf, l.slots[0])
}

fn text(buf: &Buffer, y: u16, x: u16, w: u16) -> String {
    (x..x + w).map(|x| buf[(x, y)].symbol()).collect()
}

#[test]
fn the_why_card_may_be_taller_than_a_list_card() {
    let rows = (0..40)
        .map(|i| row(&format!("r{i}"), "", None))
        .collect::<Vec<_>>();
    assert_eq!(card_height(&why(rows.clone())), TOP + WHY_DETAIL_MAX);
    let mut cpu = why(rows);
    cpu.id = CardId::Cpu;
    cpu.chart = Some(ChartSpec {
        series: SeriesId::CpuTotal,
        scale: ScaleMode::Fixed(0.0..100.0),
    });
    assert_eq!(card_height(&cpu), CARD_H + super::DETAIL_MAX);
}

#[test]
fn a_warning_word_is_drawn_in_its_own_colour_and_the_rest_in_the_normal_text() {
    let (buf, s) = drawn(why(vec![
        row("Memory", "Slow", Some(Token::Warn)),
        row("CPU", "Note", None),
    ]));
    let (c, y) = (s.card, s.card.y + TOP);
    let pal = palette(ThemeChoice::Dark);
    let rgb = |t| Color::Rgb(pal.get(t).0, pal.get(t).1, pal.get(t).2);
    assert_eq!(text(&buf, y, c.x + c.w - 5, 4), "Slow");
    assert_eq!(buf[(c.x + c.w - 2, y)].fg, rgb(Token::Warn));
    assert_eq!(buf[(c.x + c.w - 2, y + 1)].fg, rgb(Token::Text));
}

#[test]
fn a_sentence_longer_than_the_card_ends_in_an_ellipsis_inside_it() {
    let long =
        "Programs are waiting for memory and this sentence is far too long to fit on one line here";
    let (buf, s) = drawn(why(vec![row(long, "", None)]));
    let (c, y) = (s.card, s.card.y + TOP);
    let inner = c.w - 2;
    assert!(text(&buf, y, c.x + 1, inner).ends_with('\u{2026}'));
    assert_eq!(text(&buf, y, c.x + 1, 8), "Programs");
    assert_eq!(
        buf[(c.x + c.w - 1, y)].symbol(),
        " ",
        "nothing spills into the card's right edge"
    );
}

#[test]
fn a_short_report_still_fills_a_grid_row_and_its_text_sits_under_the_value() {
    let m = why(vec![row("CPU", "Note", None)]);
    assert!(card_height(&m) < CARD_H);
    let (buf, s) = drawn(m);
    assert_eq!(s.card.h, CARD_H, "the grid never goes below its row height");
    assert_eq!(text(&buf, s.card.y + TOP, s.card.x + 1, 3), "CPU");
}
