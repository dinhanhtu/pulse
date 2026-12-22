use super::*;

fn run(keys: &[Key], fold: &mut FoldState, mode: &mut KeyMode) -> Vec<Command> {
    let mut left = Vec::new();
    for k in keys {
        if let Some(c) = map(*k, *mode)
            && !apply_view(c, fold, mode)
        {
            left.push(c);
        }
    }
    left
}

#[test]
fn navigation_and_toggle_work_with_arrows_and_vi_keys() {
    use Command::*;
    for (key, cmd) in [
        (Key::Up, FocusPrev),
        (Key::Down, FocusNext),
        (Key::Tab, FocusNext),
        (Key::BackTab, FocusPrev),
        (Key::Left, Collapse),
        (Key::Right, Expand),
        (Key::Enter, Toggle),
        (Key::Space, Toggle),
        (Key::Char('k'), FocusPrev),
        (Key::Char('j'), FocusNext),
        (Key::Char('h'), Collapse),
        (Key::Char('l'), Expand),
        (Key::Char('q'), Quit),
        (Key::Ctrl('c'), Quit),
        (Key::Esc, Cancel),
    ] {
        assert_eq!(map(key, KeyMode::Normal), Some(cmd), "{key:?}");
    }
    assert_eq!(map(Key::Char('?'), KeyMode::Normal), None);
}

#[test]
fn view_commands_change_the_fold_and_the_rest_are_returned() {
    let (mut fold, mut mode) = (FoldState::default(), KeyMode::Normal);
    let left = run(
        &[
            Key::Char('m'),
            Key::Char('f'),
            Key::Char('t'),
            Key::Down,
            Key::Char('x'),
            Key::Char('Z'),
        ],
        &mut fold,
        &mut mode,
    );
    assert_eq!(
        left,
        [
            Command::FocusNext,
            Command::Signal(Sig::Term),
            Command::Signal(Sig::Cont)
        ]
    );
    assert_eq!(fold.sort, SortKey::Mem);
    assert_eq!(fold.proc_mode, ProcMode::Flat);
    assert_eq!(fold.theme, pulse_core::fold::ThemeChoice::Light);
}

#[test]
fn the_sort_key_twice_flips_the_direction() {
    let (mut fold, mut mode) = (FoldState::default(), KeyMode::Normal);
    run(&[Key::Char('c')], &mut fold, &mut mode);
    assert!(!fold.sort_desc);
}

#[test]
fn in_the_search_box_letters_are_text_and_quit_is_not_a_letter() {
    let (mut fold, mut mode) = (FoldState::default(), KeyMode::Normal);
    let left = run(
        &[
            Key::Char('/'),
            Key::Char('q'),
            Key::Char('x'),
            Key::Space,
            Key::Char('y'),
            Key::Backspace,
        ],
        &mut fold,
        &mut mode,
    );
    assert!(left.is_empty());
    assert_eq!((fold.filter.as_str(), mode), ("qx ", KeyMode::Filter));
    run(&[Key::Enter], &mut fold, &mut mode);
    assert_eq!((fold.filter.as_str(), mode), ("qx ", KeyMode::Normal));
    run(&[Key::Char('/'), Key::Esc], &mut fold, &mut mode);
    assert_eq!((fold.filter.as_str(), mode), ("", KeyMode::Normal));
    assert_eq!(map(Key::Ctrl('c'), KeyMode::Filter), Some(Command::Quit));
}
