use pulse_core::SeriesId;
use pulse_scene::model::{CardModel, ChartSpec, ScaleMode};
use pulse_scene::{CardId, Palette, ThemeChoice, Token, palette};
use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::Rect as TuiRect;
use ratatui::style::Color;

use super::paint;
use crate::layout::{CARD_H, Slot, Want, plan};

fn model(title: &str, value: &str, subtitle: &str, chart: bool) -> CardModel {
    CardModel {
        id: CardId::Cpu,
        title: title.into(),
        value: value.into(),
        subtitle: subtitle.into(),
        accent: Token::AccentCpu,
        chart: chart.then_some(ChartSpec {
            series: SeriesId::CpuTotal,
            scale: ScaleMode::Fixed(0.0..100.0),
        }),
        detail: Vec::new(),
        expanded: false,
    }
}

fn skipped(b: &Buffer, x: u16, y: u16) -> bool {
    b[(x, y)].diff_option == CellDiffOption::Skip
}

fn rgb(p: &Palette, t: Token) -> Color {
    let c = p.get(t);
    Color::Rgb(c.0, c.1, c.2)
}

fn setup(
    models: &[CardModel],
    live: bool,
    theme: ThemeChoice,
) -> (Buffer, Vec<Slot>, &'static Palette) {
    let slots = plan(80, 20, &vec![CARD_H; models.len()], Want::default()).slots;
    let pal = palette(theme);
    let mut buf = Buffer::empty(TuiRect::new(0, 0, 80, 20));
    paint(&mut buf, &slots, models, pal, live);
    (buf, slots, pal)
}

fn row(buf: &Buffer, y: u16, x: u16, w: u16) -> String {
    (x..x + w)
        .map(|x| buf[(x, y)].symbol().to_string())
        .collect()
}

#[test]
fn title_value_and_subtitle_land_on_the_first_two_rows() {
    let m = [model("CPU", "37 %", "8 cores", true)];
    let (buf, s, _) = setup(&m, false, ThemeChoice::Dark);
    let c = s[0].card;
    assert_eq!(row(&buf, c.y, c.x + 1, 3), "CPU");
    assert_eq!(row(&buf, c.y + 1, c.x + 1, 4), "37 %");
    assert!(row(&buf, c.y, c.x, c.w).trim_end().ends_with("8 cores"));
}

#[test]
fn colours_come_from_the_palette_for_both_themes() {
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        let m = [model("CPU", "1 %", "x", true)];
        let (buf, s, pal) = setup(&m, false, theme);
        let c = s[0].card;
        assert_eq!(buf[(c.x + 2, c.y + 1)].bg, rgb(pal, Token::Card));
        assert_eq!(
            buf[(c.x + 1, c.y)].fg,
            rgb(pal, Token::TextDim),
            "as in the window"
        );
        assert_eq!(buf[(c.x + 1, c.y + 1)].fg, rgb(pal, Token::Text));
        assert_eq!(buf[(79, 19)].bg, rgb(pal, Token::Bg), "outside any card");
    }
}

#[test]
fn chart_cells_are_blanks_until_the_images_are_live_then_skipped() {
    let m = [model("CPU", "1 %", "x", true)];
    let (before, s, pal) = setup(&m, false, ThemeChoice::Dark);
    let (after, _, _) = setup(&m, true, ThemeChoice::Dark);
    let ch = s[0].chart;
    for y in ch.y..ch.y + ch.h {
        for x in ch.x..ch.x + ch.w {
            assert!(!skipped(&before, x, y));
            assert_eq!(before[(x, y)].symbol(), " ");
            assert_eq!(before[(x, y)].bg, rgb(pal, Token::Card));
            assert!(skipped(&after, x, y), "({x},{y})");
        }
    }
    let c = s[0].card;
    assert!(!skipped(&after, c.x, ch.y), "the margin stays text");
    assert!(
        !skipped(&after, ch.x, ch.y + ch.h),
        "the row under the chart stays text"
    );
}

#[test]
fn a_card_without_a_chart_reserves_nothing() {
    let m = [model("Battery", "80 %", "charging", false)];
    let (buf, s, _) = setup(&m, true, ThemeChoice::Dark);
    let ch = s[0].chart;
    assert!(!skipped(&buf, ch.x, ch.y));
}

#[test]
fn long_text_is_cut_at_the_card_edge_and_never_overwrites_the_title() {
    let long = "x".repeat(200);
    let m = [model("Network", &long, &long, true)];
    let (buf, s, _) = setup(&m, false, ThemeChoice::Dark);
    let c = s[0].card;
    assert_eq!(row(&buf, c.y, c.x + 1, 7), "Network");
    let next = (c.x + c.w < 80).then(|| buf[(c.x + c.w, c.y)].bg);
    assert!(next.is_none() || next != Some(rgb(palette(ThemeChoice::Dark), Token::Card)));
    assert_eq!(
        row(&buf, c.y + 1, c.x + 1, c.w - 2),
        "x".repeat(usize::from(c.w) - 2)
    );
}
