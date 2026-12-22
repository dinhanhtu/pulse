//! The action keys `x X z Z r`: they ask first, and only where the panel has the focus. Every
//! test answers the box with n or Esc, so the `sleep` it asks about is never signalled.

use std::time::Instant;

use pulse_scene::keys::Key;

use super::tests::press;
use super::tests_procs::{down_to, open};
use crate::dialog::tests::Sleeper;

#[test]
fn x_asks_first_naming_the_pid_and_n_leaves_the_process_alone() {
    let mut c = Sleeper::new();
    let mut u = open(false, &c);
    down_to(&mut u, "sleep");
    press(&mut u, &[Key::Char('x')]);
    let text = u.dialog.describe().expect("asks");
    assert!(
        text.contains(&c.pid().to_string()) && text.contains("TERM"),
        "{text}"
    );
    press(&mut u, &[Key::Char('q'), Key::Down, Key::Char('/')]);
    assert!(u.dialog.is_open(), "the box swallowed them");
    assert!(!press(&mut u, &[Key::Char('n')]));
    assert!(!u.dialog.is_open() && c.alive());
}

#[test]
fn each_action_key_asks_for_its_own_action() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    down_to(&mut u, "sleep");
    for (k, word) in [
        ('x', "TERM"),
        ('X', "KILL"),
        ('z', "STOP"),
        ('Z', "CONT"),
        ('r', "nice"),
    ] {
        press(&mut u, &[Key::Char(k)]);
        let text = u.dialog.describe().unwrap_or_default();
        assert!(
            text.to_lowercase().contains(&word.to_lowercase()),
            "{k}: {text}"
        );
        press(&mut u, &[Key::Esc]);
    }
}

#[test]
fn an_action_key_on_a_group_or_with_nothing_picked_says_so_and_asks_nothing() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    press(&mut u, &[Key::Char('x')]);
    assert!(!u.dialog.is_open());
    assert!(
        u.dialog
            .toast(Instant::now())
            .is_some_and(|t| t.contains("Select"))
    );
    press(&mut u, &[Key::Down, Key::Char('x')]);
    assert!(!u.dialog.is_open(), "a group is not a process");
}

#[test]
fn action_keys_do_nothing_while_a_card_has_the_focus_or_the_panel_is_closed() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    down_to(&mut u, "sleep");
    press(&mut u, &[Key::Tab, Key::Char('x')]);
    assert!(!u.dialog.is_open());
    press(
        &mut u,
        &[Key::Tab, Key::Tab, Key::Tab, Key::Left, Key::Char('x')],
    );
    assert!(!u.dialog.is_open() && !u.panel_open());
}

#[test]
fn read_only_has_no_action_key_at_all() {
    let c = Sleeper::new();
    let mut u = open(true, &c);
    down_to(&mut u, "sleep");
    for k in ['x', 'X', 'z', 'Z', 'r'] {
        press(&mut u, &[Key::Char(k)]);
        assert!(!u.dialog.is_open(), "{k}");
        assert!(u.dialog.toast(Instant::now()).is_none(), "{k} is silent");
    }
}
