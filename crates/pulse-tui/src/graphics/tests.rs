use super::tmux::{parse_origin, passthrough_on, wrap};
use super::*;

#[test]
fn wrap_doubles_every_escape_and_frames_with_dcs() {
    let w = wrap(b"\x1b_Ga=T;AAAA\x1b\\");
    assert_eq!(w, b"\x1bPtmux;\x1b\x1b_Ga=T;AAAA\x1b\x1b\\\x1b\\".to_vec());
}

#[test]
fn passthrough_values_on_and_all_count_as_on() {
    assert!(passthrough_on("on\n"));
    assert!(passthrough_on("all\n"));
    assert!(!passthrough_on("off\n"));
    assert!(!passthrough_on(""));
}

#[test]
fn pane_origin_is_left_then_top_and_defaults_to_zero() {
    assert_eq!(parse_origin("12 3\n"), (12, 3));
    assert_eq!(parse_origin("garbage"), (0, 0));
}

#[test]
fn refusal_names_the_fix_exactly() {
    let msg = NoGraphics {
        reason: Reason::TmuxNoPassthrough,
    }
    .to_string();
    assert!(msg.contains("tmux set -g allow-passthrough on"), "{msg}");
}

#[test]
fn no_protocol_message_names_what_was_tried_the_cause_and_the_fix() {
    let msg = NoGraphics {
        reason: Reason::Timeout,
    }
    .to_string();
    for needle in ["kitty", "sixel", "SSH", "Termius", "console", "--graphics"] {
        assert!(msg.contains(needle), "missing {needle}: {msg}");
    }
}
