use std::time::{Duration, Instant};

use super::detect::detect;
use super::tests_detect::{DA1_SIXEL, KITTY_OK, io_with, tmux_env};
use super::*;

#[test]
fn tmux_with_passthrough_off_is_refused_even_when_forced() {
    for forced in [None, Some(Protocol::Kitty)] {
        let (mut io, sent) = io_with(&[(1, KITTY_OK)]);
        let e = detect(&mut io, forced, &tmux_env(false)).unwrap_err();
        assert_eq!(e.reason, Reason::TmuxNoPassthrough);
        assert!(sent.0.borrow().is_empty());
    }
}

#[test]
fn inside_tmux_the_kitty_query_is_wrapped_and_the_early_da1_does_not_end_the_wait() {
    let cell = Env {
        cell_px: Some((8, 16)),
        ..tmux_env(true)
    };
    // tmux answers DA1 at once; the outer terminal's kitty reply comes 60 ms later.
    let (mut io, sent) = io_with(&[(1, DA1_SIXEL), (60, KITTY_OK)]);
    let caps = detect(&mut io, None, &cell).unwrap();
    assert_eq!(caps.graphics, Protocol::Kitty);
    assert!(caps.in_tmux && caps.passthrough);
    assert!(sent.0.borrow().starts_with(b"\x1bPtmux;\x1b\x1b_Gi=31"));
}

#[test]
fn inside_tmux_without_a_kitty_reply_the_sixel_verdict_waits_the_full_timeout() {
    let cell = Env {
        cell_px: Some((8, 16)),
        ..tmux_env(true)
    };
    let (mut io, _) = io_with(&[(1, DA1_SIXEL)]);
    let t = Instant::now();
    let caps = detect(&mut io, None, &cell).unwrap();
    assert_eq!(caps.graphics, Protocol::Sixel);
    assert!(
        t.elapsed() >= Duration::from_millis(480),
        "{:?}",
        t.elapsed()
    );
}
