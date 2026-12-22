use pulse_core::fold::{CardId, FoldState, SortKey};
use pulse_scene::keys::KeyMode;
use pulse_scene::{ThemeChoice, Token, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as TuiRect;
use ratatui::style::Color;

use super::paint::{View, paint};
use super::tests::table;
use super::*;
use crate::graphics::Rect;

struct Rig {
    fold: FoldState,
    panel: ProcPanel,
}

/// An open panel with every group opened (nginx 1 %, worker 2 %, firefox 3 %).
fn rig() -> Rig {
    let mut fold = FoldState::default();
    fold.expanded_cards.insert(CardId::Processes);
    let mut panel = ProcPanel::default();
    panel.sync(Some(&table([1.0, 2.0, 3.0])), &mut fold, true);
    fold.folded_units.clear();
    panel.mark_dirty();
    panel.sync(Some(&table([1.0, 2.0, 3.0])), &mut fold, false);
    Rig { fold, panel }
}

fn draw(r: &Rig, w: u16, h: u16, mode: KeyMode, focused: bool) -> Buffer {
    let mut buf = Buffer::empty(TuiRect::new(0, 0, w, h + 2));
    let v = View {
        panel: &r.panel,
        fold: &r.fold,
        mode,
        focused,
    };
    let area = Rect { x: 0, y: 1, w, h };
    paint(&mut buf, area, &v, palette(ThemeChoice::Dark));
    buf
}

fn line(b: &Buffer, y: u16) -> String {
    (0..b.area.width).map(|x| b[(x, y)].symbol()).collect()
}

fn text(b: &Buffer) -> Vec<String> {
    (0..b.area.height).map(|y| line(b, y)).collect()
}

fn find(b: &Buffer, needle: &str) -> Option<u16> {
    (0..b.area.height).find(|&y| line(b, y).contains(needle))
}

#[test]
fn an_open_panel_shows_head_toolbar_column_heads_and_the_rows_in_order() {
    let b = draw(&rig(), 80, 14, KeyMode::Normal, false);
    let l = text(&b);
    assert!(l[1].starts_with(" Processes \u{25be}"), "{:?}", l[1]);
    assert!(l[1].contains("3 processes") && l[1].contains("4 units"));
    assert!(l[2].contains("grouped") && l[2].contains("cpu\u{25be}"));
    assert!(l[3].contains("NAME") && l[3].contains("CPU") && l[3].contains("MEM"));
    let (g, w) = (
        find(&b, "system.slice").unwrap(),
        find(&b, "worker").unwrap(),
    );
    assert!(g < w && w < find(&b, "user.slice").unwrap().max(w + 1));
    assert!(l[w as usize].contains("2.0%") && l[w as usize].contains("worker"));
}

#[test]
fn a_group_shows_its_fold_state_and_its_total_not_clamped_to_one_core() {
    let mut r = rig();
    r.panel
        .sync(Some(&table([80.0, 90.0, 3.0])), &mut r.fold, true);
    let b = draw(&r, 80, 14, KeyMode::Normal, false);
    let g = find(&b, "system.slice").unwrap();
    assert!(line(&b, g).contains("\u{25be} system.slice"));
    assert!(line(&b, g).contains("170%"), "{:?}", line(&b, g));
    r.fold
        .folded_units
        .insert(pulse_core::procs::UnitPath::parse("/system.slice"));
    r.panel.mark_dirty();
    r.panel
        .sync(Some(&table([80.0, 90.0, 3.0])), &mut r.fold, false);
    let b = draw(&r, 80, 14, KeyMode::Normal, false);
    assert!(find(&b, "\u{25b8} system.slice").is_some());
    assert!(find(&b, "nginx").is_none());
}

#[test]
fn a_folded_panel_is_two_lines_and_lists_nothing() {
    let mut r = rig();
    r.fold.expanded_cards.clear();
    let b = draw(&r, 80, 2, KeyMode::Normal, false);
    assert!(line(&b, 1).starts_with(" Processes \u{25b8}"));
    assert!(line(&b, 2).contains("Enter"));
    assert!(find(&b, "nginx").is_none());
}

#[test]
fn the_search_line_shows_the_text_and_a_cursor_only_while_typing() {
    let mut r = rig();
    assert!(line(&draw(&r, 80, 14, KeyMode::Normal, false), 2).contains("/ search"));
    r.fold.set_filter("fire");
    let typing = line(&draw(&r, 80, 14, KeyMode::Filter, false), 2);
    assert!(typing.contains("/ fire\u{2588}"), "{typing:?}");
    let done = line(&draw(&r, 80, 14, KeyMode::Normal, false), 2);
    assert!(done.contains("/ fire") && !done.contains('\u{2588}'));
}

#[test]
fn the_sort_key_and_direction_are_named() {
    let mut r = rig();
    r.fold.set_sort(SortKey::Mem);
    assert!(line(&draw(&r, 80, 14, KeyMode::Normal, false), 2).contains("mem\u{25be}"));
    r.fold.set_sort(SortKey::Mem);
    assert!(line(&draw(&r, 80, 14, KeyMode::Normal, false), 2).contains("mem\u{25b4}"));
}

#[test]
fn the_cursor_row_is_highlighted_and_the_focused_panel_marks_it_with_a_bar() {
    let mut r = rig();
    r.panel.step(1);
    r.panel.step(1);
    let y = 4 + r.panel.cursor_index() as u16 - 1 + 1;
    let pal = palette(ThemeChoice::Dark);
    let c = pal.get(Token::CardHover);
    let b = draw(&r, 80, 14, KeyMode::Normal, true);
    assert_eq!(b[(10, y)].bg, Color::Rgb(c.0, c.1, c.2), "{:?}", text(&b));
    assert_eq!(b[(0, y)].symbol(), "\u{258c}");
    assert_ne!(b[(10, y + 1)].bg, Color::Rgb(c.0, c.1, c.2));
    let unfocused = draw(&r, 80, 14, KeyMode::Normal, false);
    assert_ne!(unfocused[(0, y)].symbol(), "\u{258c}");
}

#[test]
fn a_short_area_draws_a_window_that_contains_the_cursor() {
    let mut r = rig();
    for _ in 0..r.panel.rows().len() {
        r.panel.step(1);
    }
    let last = r.panel.cursor_row().unwrap().label.clone();
    let b = draw(&r, 80, 6, KeyMode::Normal, true);
    assert!(find(&b, &last).is_some(), "{:?}", text(&b));
    assert!(find(&b, "system.slice").is_none() || r.panel.rows().len() <= 3);
}

#[test]
fn a_narrow_terminal_keeps_cpu_and_memory_and_never_overflows_the_row() {
    let b = draw(&rig(), 40, 14, KeyMode::Normal, false);
    let l = text(&b);
    let y = find(&b, "firefox").unwrap();
    assert!(l[y as usize].contains('%'));
    assert!(!l[3].contains("PID") && !l[3].contains("USER"));
    assert_eq!(l[y as usize].chars().count(), 40);
}
