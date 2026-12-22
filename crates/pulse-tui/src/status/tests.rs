use pulse_scene::{ThemeChoice, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as TuiRect;

use super::*;

fn s() -> Status<'static> {
    Status {
        toast: None,
        mode: KeyMode::Normal,
        dialog: false,
        in_panel: false,
        actions: true,
    }
}

#[test]
fn a_result_replaces_the_hints() {
    let t = Status {
        toast: Some("Done: TERM pid 4"),
        ..s()
    };
    assert_eq!(text(&t), "Done: TERM pid 4");
}

#[test]
fn the_hints_follow_what_the_keys_do_right_now() {
    assert!(text(&s()).contains("Tab focus") && text(&s()).contains("q quit"));
    let typing = Status {
        mode: KeyMode::Filter,
        in_panel: true,
        ..s()
    };
    assert!(text(&typing).contains("Esc clear"));
    let ask = Status {
        dialog: true,
        mode: KeyMode::Filter,
        ..s()
    };
    assert!(
        text(&ask).starts_with("y confirm"),
        "the box outranks everything"
    );
}

#[test]
fn the_action_keys_are_advertised_only_where_they_are_bound() {
    let panel = Status {
        in_panel: true,
        ..s()
    };
    assert!(text(&panel).contains("x term") && text(&panel).contains("r renice"));
    let ro = Status {
        in_panel: true,
        actions: false,
        ..s()
    };
    assert!(!text(&ro).contains("x term") && text(&ro).contains("read-only"));
    assert!(
        !text(&s()).contains("x term"),
        "not while a card has the focus"
    );
}

#[test]
fn a_long_line_is_cut_at_the_edge_of_the_row() {
    let mut b = Buffer::empty(TuiRect::new(0, 0, 30, 2));
    let row = Rect {
        x: 0,
        y: 1,
        w: 30,
        h: 1,
    };
    paint(
        &mut b,
        row,
        &Status {
            in_panel: true,
            ..s()
        },
        palette(ThemeChoice::Dark),
    );
    let l: String = (0..30).map(|x| b[(x, 1)].symbol()).collect();
    assert!(l.starts_with(" \u{2191}\u{2193} select"), "{l:?}");
    assert!(b[(0, 0)].symbol() == " ");
}
