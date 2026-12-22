use std::cell::Cell;

use super::*;
use crate::graphics::Protocol;

#[test]
fn restore_deletes_kitty_images_then_returns_to_the_main_screen() {
    assert_eq!(
        restore_bytes(Some(Protocol::Kitty), false),
        b"\x1b_Ga=d,d=a\x1b\\\x1b[?25h\x1b[?1049l\x1b[0m"
    );
}

#[test]
fn restore_wraps_the_kitty_delete_for_tmux() {
    let b = restore_bytes(Some(Protocol::Kitty), true);
    assert!(b.starts_with(b"\x1bPtmux;\x1b\x1b_Ga=d,d=a\x1b\x1b\\\x1b\\"));
    assert!(b.ends_with(b"\x1b[?25h\x1b[?1049l\x1b[0m"));
}

#[test]
fn sixel_has_nothing_to_delete() {
    assert_eq!(
        restore_bytes(Some(Protocol::Sixel), false),
        b"\x1b[?25h\x1b[?1049l\x1b[0m"
    );
}

#[test]
fn the_restorer_acts_once_with_the_armed_bytes() {
    let r = Restorer::new();
    assert!(!r.run(|_| panic!("never armed")));
    r.arm(b"abc".to_vec());
    let seen = Cell::new(0);
    assert!(r.run(|b| {
        assert_eq!(b, b"abc");
        seen.set(seen.get() + 1);
    }));
    assert!(
        !r.run(|_| seen.set(seen.get() + 1)),
        "second exit is a no-op"
    );
    assert_eq!(seen.get(), 1);
}

#[test]
fn arming_again_replaces_the_bytes_but_keeps_one_restore() {
    let r = Restorer::new();
    r.arm(b"one".to_vec());
    r.arm(b"two".to_vec());
    let got = Cell::new(Vec::new());
    assert!(r.run(|b| got.set(b.to_vec())));
    assert_eq!(got.take(), b"two");
    assert!(!r.run(|_| {}));
}
