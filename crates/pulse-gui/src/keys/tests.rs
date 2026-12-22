use super::*;

fn press(key: EKey, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn arrows_enter_space_and_tab_reach_the_shared_map() {
    let none = Modifiers::NONE;
    let cases = [
        (EKey::ArrowUp, Key::Up),
        (EKey::ArrowDown, Key::Down),
        (EKey::ArrowLeft, Key::Left),
        (EKey::ArrowRight, Key::Right),
        (EKey::Enter, Key::Enter),
        (EKey::Space, Key::Space),
        (EKey::Tab, Key::Tab),
    ];
    for (e, k) in cases {
        assert_eq!(translate(&press(e, none)), Some(k), "{e:?}");
    }
    assert_eq!(
        translate(&press(EKey::Tab, Modifiers::SHIFT)),
        Some(Key::BackTab)
    );
}

#[test]
fn a_release_is_not_a_press() {
    let Event::Key { key, modifiers, .. } = press(EKey::Enter, Modifiers::NONE) else {
        unreachable!()
    };
    let up = Event::Key {
        key,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers,
    };
    assert_eq!(translate(&up), None);
}

#[test]
fn letters_come_from_text_and_space_is_not_counted_twice() {
    assert_eq!(translate(&Event::Text("j".into())), Some(Key::Char('j')));
    assert_eq!(translate(&Event::Text(" ".into())), None);
    assert_eq!(translate(&Event::Text("jk".into())), None);
    assert_eq!(translate(&press(EKey::J, Modifiers::NONE)), None);
}

#[test]
fn ctrl_c_quits_but_plain_c_is_the_sort_letter() {
    assert_eq!(
        translate(&press(EKey::C, Modifiers::CTRL)),
        Some(Key::Ctrl('c'))
    );
    assert_eq!(translate(&press(EKey::C, Modifiers::NONE)), None);
}
