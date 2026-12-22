use super::*;
use crossterm::event::{KeyEventKind, KeyEventState};

fn ev(code: KeyCode, mods: KeyModifiers, kind: KeyEventKind) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: mods,
        kind,
        state: KeyEventState::NONE,
    }
}

fn press(code: KeyCode) -> KeyEvent {
    ev(code, KeyModifiers::NONE, KeyEventKind::Press)
}

#[test]
fn named_keys_reach_the_shared_map() {
    for (code, key) in [
        (KeyCode::Up, Key::Up),
        (KeyCode::Down, Key::Down),
        (KeyCode::Left, Key::Left),
        (KeyCode::Right, Key::Right),
        (KeyCode::Enter, Key::Enter),
        (KeyCode::Tab, Key::Tab),
        (KeyCode::BackTab, Key::BackTab),
        (KeyCode::Esc, Key::Esc),
        (KeyCode::Backspace, Key::Backspace),
        (KeyCode::Char(' '), Key::Space),
        (KeyCode::Char('x'), Key::Char('x')),
        (KeyCode::Char('X'), Key::Char('X')),
        (KeyCode::Char('/'), Key::Char('/')),
    ] {
        assert_eq!(translate(press(code)), Some(key), "{code:?}");
    }
}

#[test]
fn shift_tab_is_back_tab_whichever_way_the_terminal_reports_it() {
    let e = ev(KeyCode::Tab, KeyModifiers::SHIFT, KeyEventKind::Press);
    assert_eq!(translate(e), Some(Key::BackTab));
}

#[test]
fn control_letters_are_ctrl_and_alt_is_not_a_key_of_ours() {
    let ctrl = ev(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
        KeyEventKind::Press,
    );
    assert_eq!(translate(ctrl), Some(Key::Ctrl('c')));
    let alt = ev(KeyCode::Char('x'), KeyModifiers::ALT, KeyEventKind::Press);
    assert_eq!(translate(alt), None);
}

#[test]
fn a_release_is_ignored_and_a_repeat_counts_as_a_press() {
    let up = ev(
        KeyCode::Char('j'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    );
    assert_eq!(translate(up), None);
    let held = ev(KeyCode::Char('j'), KeyModifiers::NONE, KeyEventKind::Repeat);
    assert_eq!(translate(held), Some(Key::Char('j')));
}

#[test]
fn keys_the_map_has_no_use_for_are_dropped() {
    assert_eq!(translate(press(KeyCode::F(5))), None);
    assert_eq!(translate(press(KeyCode::Home)), None);
}
