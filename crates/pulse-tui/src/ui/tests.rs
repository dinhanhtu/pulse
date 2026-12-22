//! FR-032: the terminal's keys, against the same `FoldState` the window changes.

use std::time::Instant;

use pulse_core::fold::{CardId, FoldState, SortKey};
use pulse_scene::keys::{Key, KeyMode};

use super::Ui;

pub(super) const IDS: [CardId; 4] = [CardId::Cpu, CardId::Memory, CardId::Disk, CardId::Processes];

pub(super) fn ui() -> Ui {
    Ui::new(FoldState::default(), false)
}

/// Presses the keys in order; true as soon as one of them quits.
pub(super) fn press(u: &mut Ui, keys: &[Key]) -> bool {
    keys.iter().any(|&k| u.key(k, &IDS, Instant::now()))
}

#[test]
fn tab_walks_the_cards_then_the_panel_and_wraps_and_back_tab_reverses() {
    let mut u = ui();
    let mut seen = Vec::new();
    for _ in 0..5 {
        press(&mut u, &[Key::Tab]);
        seen.push(u.focus);
    }
    let want = [
        CardId::Cpu,
        CardId::Memory,
        CardId::Disk,
        CardId::Processes,
        CardId::Cpu,
    ];
    assert_eq!(seen, want.map(Some));
    press(&mut u, &[Key::BackTab]);
    assert_eq!(u.focus, Some(CardId::Processes));
}

#[test]
fn up_down_j_k_move_the_card_focus_while_a_card_has_it() {
    let mut u = ui();
    press(&mut u, &[Key::Down, Key::Char('j')]);
    assert_eq!(u.focus, Some(CardId::Memory));
    press(&mut u, &[Key::Up, Key::Char('k')]);
    assert_eq!(
        u.focus,
        Some(CardId::Processes),
        "k from the first card wraps"
    );
}

#[test]
fn enter_space_right_left_fold_the_focused_card_like_the_window() {
    let mut u = ui();
    press(&mut u, &[Key::Enter]);
    assert!(
        u.fold.expanded_cards.is_empty(),
        "no focus, nothing to fold"
    );
    press(&mut u, &[Key::Tab, Key::Enter]);
    assert!(u.fold.is_expanded(CardId::Cpu));
    press(&mut u, &[Key::Space]);
    assert!(!u.fold.is_expanded(CardId::Cpu));
    press(&mut u, &[Key::Right, Key::Right]);
    assert!(u.fold.is_expanded(CardId::Cpu));
    press(&mut u, &[Key::Char('h')]);
    assert!(!u.fold.is_expanded(CardId::Cpu));
}

#[test]
fn q_and_ctrl_c_quit_and_nothing_else_does() {
    assert!(press(&mut ui(), &[Key::Char('q')]));
    assert!(press(&mut ui(), &[Key::Ctrl('c')]));
    assert!(!press(
        &mut ui(),
        &[Key::Esc, Key::Char('x'), Key::Char('t'), Key::Enter]
    ));
}

#[test]
fn t_toggles_the_theme_and_sort_and_view_keys_need_the_panel_open() {
    let mut u = ui();
    let theme = u.fold.theme;
    press(&mut u, &[Key::Char('t')]);
    assert_ne!(u.fold.theme, theme);
    let before = u.fold.clone();
    press(&mut u, &[Key::Char('m'), Key::Char('f')]);
    assert_eq!(
        u.fold, before,
        "closed panel: sort and view keys do nothing"
    );
    u.fold.expanded_cards.insert(CardId::Processes);
    press(&mut u, &[Key::Char('m')]);
    assert_eq!(u.fold.sort, SortKey::Mem);
    press(&mut u, &[Key::Char('f')]);
    assert_ne!(u.fold.proc_mode, before.proc_mode);
}

#[test]
fn slash_opens_the_panel_focuses_it_and_types_into_the_search() {
    let mut u = ui();
    press(&mut u, &[Key::Char('/')]);
    assert!(u.fold.is_expanded(CardId::Processes));
    assert_eq!(
        (u.focus, u.mode),
        (Some(CardId::Processes), KeyMode::Filter)
    );
    assert!(!press(
        &mut u,
        &[Key::Char('q'), Key::Char('f'), Key::Space, Key::Char('x')]
    ));
    assert_eq!(u.fold.filter, "qf x", "letters are text, not commands");
    press(&mut u, &[Key::Backspace]);
    assert_eq!(u.fold.filter, "qf ");
    press(&mut u, &[Key::Enter]);
    assert_eq!((u.mode, u.fold.filter.as_str()), (KeyMode::Normal, "qf "));
    press(&mut u, &[Key::Esc]);
    assert!(u.fold.filter.is_empty(), "Esc clears an accepted search");
}

#[test]
fn esc_while_typing_clears_and_leaves_the_search() {
    let mut u = ui();
    press(&mut u, &[Key::Char('/'), Key::Char('a'), Key::Esc]);
    assert_eq!((u.mode, u.fold.filter.is_empty()), (KeyMode::Normal, true));
}

#[test]
fn ctrl_c_quits_even_while_typing() {
    assert!(press(
        &mut ui(),
        &[Key::Char('/'), Key::Char('a'), Key::Ctrl('c')]
    ));
}
