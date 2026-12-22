//! FR-032 / TC-033: the window and the terminal read the same keys and fold the same way. The
//! window's events and the terminal's key events go through their own translators and must meet
//! at one `Key`; the same keys must leave the window's `View` and the terminal's `Ui` with the
//! same fold state and the same focus.
#![cfg(all(feature = "gui", feature = "tui"))]

mod keys_rig;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use eframe::egui::{Event, Key as EKey, Modifiers};
use keys_rig::*;
use pulse_core::fold::CardId;
use pulse_gui::keys::translate as gui_key;
use pulse_scene::keys::Key;
use pulse_tui::input::translate as tui_key;

#[test]
fn every_key_of_the_map_arrives_as_the_same_key_from_both_front_ends() {
    let keys = [
        Key::Up,
        Key::Down,
        Key::Left,
        Key::Right,
        Key::Enter,
        Key::Space,
        Key::Tab,
        Key::BackTab,
        Key::Esc,
        Key::Backspace,
        Key::Ctrl('c'),
    ]
    .into_iter()
    .chain("hjklqft/cmpnuxXzZr".chars().map(Key::Char));
    for k in keys {
        let p = press(k);
        assert_eq!(gui_key(&p.egui), Some(p.key), "window: {k:?}");
        assert_eq!(tui_key(p.term), Some(p.key), "terminal: {k:?}");
    }
}

#[test]
fn what_one_front_end_ignores_the_other_ignores_too() {
    let alt = tkey(KeyCode::Char('x'), KeyModifiers::ALT);
    assert_eq!(tui_key(alt), None);
    let release = KeyEvent {
        kind: KeyEventKind::Release,
        ..tkey(KeyCode::Char('q'), KeyModifiers::NONE)
    };
    assert_eq!(tui_key(release), None);
    let up = Event::Key {
        key: EKey::Enter,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    assert_eq!(gui_key(&up), None);
}

#[test]
fn the_same_keys_leave_the_window_and_the_terminal_with_the_same_fold_and_focus() {
    let seq = [
        Key::Tab,
        Key::Enter,
        Key::Space,
        Key::Right,
        Key::Right,
        Key::Left,
        Key::Tab,
        Key::Tab,
        Key::Right,
        Key::BackTab,
        Key::Char('h'),
        Key::Down,
        Key::Char('l'),
        Key::Char('t'),
        Key::Tab,
        Key::Tab,
        Key::Enter,
        Key::Char('m'),
        Key::Char('m'),
        Key::Char('f'),
        Key::Char('c'),
        Key::Char('p'),
        Key::Char('n'),
        Key::Char('u'),
        Key::Left,
        Key::Up,
        Key::Char('j'),
        Key::Char('k'),
        Key::Esc,
        Key::Char('x'),
    ];
    let mut r = Rig::new();
    for (i, k) in seq.into_iter().enumerate() {
        r.send(k);
        assert_eq!(r.view.fold, r.ui.fold, "after key {i}: {k:?}");
        assert_eq!(r.view.focus_id(), r.ui.focus, "focus after key {i}: {k:?}");
    }
}

#[test]
fn slash_opens_the_panel_in_both() {
    let mut r = Rig::new();
    r.send(Key::Char('/'));
    assert!(r.view.fold.is_expanded(CardId::Processes));
    assert_eq!(r.view.fold.expanded_cards, r.ui.fold.expanded_cards);
    assert_eq!(r.view.focus_id(), Some(CardId::Processes));
    assert_eq!(r.ui.focus, Some(CardId::Processes));
}

/// FR-014 / FR-032: a group row folds from the keyboard in the window as in the terminal. Both
/// hold the same table; every key must leave both with the same fold, focus and open panel.
#[test]
fn the_same_keys_fold_a_process_group_the_same_way_in_both() {
    let mut r = Rig::with_procs();
    for _ in 0..12 {
        if r.ui.focus == Some(CardId::Processes) {
            break;
        }
        r.send(Key::Tab);
    }
    assert_eq!(r.ui.focus, Some(CardId::Processes));
    let seq = [
        Key::Enter,
        Key::Down,
        Key::Enter,
        Key::Enter,
        Key::Right,
        Key::Right,
        Key::Left,
        Key::Space,
        Key::Char('j'),
        Key::Char('j'),
        Key::Enter,
        Key::Char('l'),
        Key::Char('k'),
        Key::Char('h'),
        Key::Down,
        Key::Down,
        Key::Down,
        Key::Left,
        Key::Up,
        Key::Space,
        Key::Up,
        Key::Up,
        Key::Enter,
    ];
    let mut folded = std::collections::BTreeSet::new();
    let mut seen = std::collections::BTreeSet::new();
    for (i, k) in seq.into_iter().enumerate() {
        r.send(k);
        assert_eq!(r.view.fold, r.ui.fold, "after key {i}: {k:?}");
        // The window keeps its rows while the panel animates shut; the terminal drops them at once.
        if r.ui.fold.is_expanded(CardId::Processes) {
            let (a, b) = (r.view.procs().rows(), r.ui.procs.rows());
            assert_eq!(a, b, "rows after key {i}: {k:?}");
        }
        let (a, b) = (r.view.procs().cursor_row(), r.ui.procs.cursor_row());
        assert_eq!(a, b, "keyboard row after key {i}: {k:?}");
        seen.extend(b.map(|c| c.pid.is_some()));
        assert_eq!(r.view.focus_id(), r.ui.focus, "focus after key {i}: {k:?}");
        folded.insert(r.ui.fold.folded_units.len());
    }
    assert_eq!(
        seen.len(),
        2,
        "the keyboard row visited groups and processes"
    );
    assert!(
        folded.len() > 1,
        "the keys really folded and unfolded groups: {folded:?}"
    );
}
