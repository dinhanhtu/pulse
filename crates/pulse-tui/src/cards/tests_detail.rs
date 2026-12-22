use pulse_core::SeriesId;
use pulse_scene::model::{CardModel, ChartSpec, DetailRow, ScaleMode};
use pulse_scene::{CardId, ThemeChoice, Token, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as TuiRect;
use ratatui::style::Color;

use super::{DETAIL_MAX, card_height, paint, paint_focus};
use crate::layout::{CARD_H, Want, plan};

fn card(id: CardId, rows: usize, expanded: bool) -> CardModel {
    CardModel {
        id,
        title: "CPU".into(),
        value: "37 %".into(),
        subtitle: "8 cores".into(),
        accent: Token::AccentCpu,
        chart: Some(ChartSpec {
            series: SeriesId::CpuTotal,
            scale: ScaleMode::Fixed(0.0..100.0),
        }),
        detail: (0..rows)
            .map(|i| DetailRow {
                label: format!("core {i}"),
                value: format!("{i}0 %"),
                chart: None,
                tone: None,
            })
            .collect(),
        expanded,
    }
}

fn row(buf: &Buffer, y: u16, x: u16, w: u16) -> String {
    (x..x + w).map(|x| buf[(x, y)].symbol()).collect()
}

/// Paints one card as tall as `card_height` wants (the layout may give it less: `rows`).
fn shown(m: CardModel, rows: u16) -> (Buffer, crate::layout::Slot) {
    let l = plan(80, rows, &[card_height(&m)], Want::default());
    let mut buf = Buffer::empty(TuiRect::new(0, 0, 80, rows));
    paint(&mut buf, &l.slots, &[m], palette(ThemeChoice::Dark), false);
    (buf, l.slots[0])
}

#[test]
fn a_card_is_as_tall_as_its_open_detail_up_to_the_cap() {
    assert_eq!(card_height(&card(CardId::Cpu, 5, false)), CARD_H);
    assert_eq!(card_height(&card(CardId::Cpu, 0, true)), CARD_H);
    assert_eq!(card_height(&card(CardId::Cpu, 3, true)), CARD_H + 3);
    assert_eq!(
        card_height(&card(CardId::Cpu, 99, true)),
        CARD_H + DETAIL_MAX
    );
}

#[test]
fn open_detail_rows_sit_under_the_chart_with_the_value_at_the_right_edge() {
    let (buf, s) = shown(card(CardId::Cpu, 3, true), 30);
    let (c, y) = (s.card, s.card.y + CARD_H);
    assert_eq!(row(&buf, y, c.x + 1, 6), "core 0");
    assert_eq!(row(&buf, y + 2, c.x + 1, 6), "core 2");
    assert_eq!(row(&buf, y + 2, c.x + c.w - 1 - 4, 4), "20 %");
    assert_eq!(row(&buf, y + 3, c.x + 1, 4).trim(), "");
}

#[test]
fn a_folded_card_shows_no_detail_even_when_it_has_rows() {
    let (buf, s) = shown(card(CardId::Cpu, 3, false), 30);
    let y = s.card.y + CARD_H;
    assert!(!row(&buf, y, 0, 80).contains("core"));
}

#[test]
fn rows_that_do_not_fit_end_in_a_count_of_the_rest() {
    let m = card(CardId::Cpu, 6, true);
    let l = plan(80, 30, &[CARD_H + 3], Want::default());
    let mut buf = Buffer::empty(TuiRect::new(0, 0, 80, 30));
    paint(&mut buf, &l.slots, &[m], palette(ThemeChoice::Dark), false);
    let y = l.slots[0].card.y + CARD_H;
    assert_eq!(row(&buf, y + 1, 1, 6), "core 1");
    assert_eq!(row(&buf, y + 2, 1, 7), "+4 more");
}

#[test]
fn the_title_carries_a_fold_marker_only_when_there_is_something_to_open() {
    let at = |m: CardModel| {
        let (buf, s) = shown(m, 20);
        row(&buf, s.card.y, s.card.x + 1, 6).trim_end().to_owned()
    };
    assert_eq!(at(card(CardId::Cpu, 2, false)), "CPU \u{25b8}");
    assert_eq!(at(card(CardId::Cpu, 2, true)), "CPU \u{25be}");
    assert_eq!(at(card(CardId::Cpu, 0, false)), "CPU");
}

#[test]
fn the_focused_card_gets_a_bar_down_its_left_edge_and_no_other_does() {
    let ms = [card(CardId::Cpu, 0, false), card(CardId::Memory, 0, false)];
    let l = plan(80, 30, &[CARD_H; 2], Want::default());
    let mut buf = Buffer::empty(TuiRect::new(0, 0, 80, 30));
    let pal = palette(ThemeChoice::Dark);
    paint(&mut buf, &l.slots, &ms, pal, false);
    paint_focus(&mut buf, &l.slots, &ms, pal, Some(CardId::Memory));
    let focus = pal.get(Token::Focus);
    let (a, b) = (l.slots[0].card, l.slots[1].card);
    for y in b.y..b.y + b.h {
        let cell = &buf[(b.x, y)];
        assert_eq!(cell.symbol(), "\u{258c}");
        assert_eq!(cell.fg, Color::Rgb(focus.0, focus.1, focus.2));
    }
    assert_ne!(buf[(a.x, a.y)].symbol(), "\u{258c}");
}
