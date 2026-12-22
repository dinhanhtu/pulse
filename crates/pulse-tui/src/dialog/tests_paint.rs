use pulse_core::actions::{ActionKind, Sig};
use pulse_scene::act::Subject;
use pulse_scene::keys::Key;
use pulse_scene::{ThemeChoice, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as TuiRect;
use ratatui::style::Modifier;

use super::paint::paint;
use super::*;
use crate::graphics::Rect;

fn open() -> Dialog {
    let mut d = Dialog::with_identity(false, 1, 1000);
    let s = Subject {
        pid: 4242,
        start_ticks: 7,
        uid: 1000,
        nice: 0,
        name: "firefox".into(),
    };
    d.request(ActionKind::Signal(Sig::Term), &s, Instant::now());
    d
}

fn draw(d: &Dialog, w: u16, h: u16) -> Buffer {
    let mut b = Buffer::empty(TuiRect::new(0, 0, w + 2, h + 2));
    paint(
        &mut b,
        Rect { x: 1, y: 1, w, h },
        d,
        palette(ThemeChoice::Dark),
    );
    b
}

fn lines(b: &Buffer) -> Vec<String> {
    (0..b.area.height)
        .map(|y| (0..b.area.width).map(|x| b[(x, y)].symbol()).collect())
        .collect()
}

fn find(b: &Buffer, s: &str) -> Option<(u16, u16)> {
    lines(b)
        .iter()
        .enumerate()
        .find_map(|(y, l)| l.find(s).map(|x| (l[..x].chars().count() as u16, y as u16)))
}

#[test]
fn a_closed_dialog_paints_nothing() {
    let b = draw(&Dialog::new(false), 60, 8);
    assert!(lines(&b).iter().all(|l| l.trim().is_empty()));
}

#[test]
fn the_box_names_the_pid_the_command_and_the_action_with_both_buttons() {
    let b = draw(&open(), 60, 8);
    let all = lines(&b).join("\n");
    for part in ["4242", "firefox", "TERM", "[ Cancel ]", "[ Terminate ]"] {
        assert!(all.contains(part), "{part} missing:\n{all}");
    }
}

#[test]
fn the_focused_button_is_reversed_and_it_starts_on_cancel() {
    let mut d = open();
    let reversed = |b: &Buffer, s: &str| {
        let (x, y) = find(b, s).unwrap();
        b[(x + 2, y)].modifier.contains(Modifier::REVERSED)
    };
    let b = draw(&d, 60, 8);
    assert!(reversed(&b, "[ Cancel ]") && !reversed(&b, "[ Terminate ]"));
    d.key(Key::Right, Instant::now());
    let b = draw(&d, 60, 8);
    assert!(!reversed(&b, "[ Cancel ]") && reversed(&b, "[ Terminate ]"));
}

#[test]
fn nothing_is_drawn_outside_the_given_area_even_when_it_is_small() {
    let b = draw(&open(), 30, 5);
    let l = lines(&b);
    assert!(l[0].trim().is_empty() && l[6].trim().is_empty(), "{l:?}");
    assert!(l.iter().all(|x| x.chars().count() == 32));
    assert!(
        l[1..6]
            .iter()
            .all(|x| x.starts_with(' ') && x.ends_with(' '))
    );
}

#[test]
fn a_description_longer_than_the_box_wraps_instead_of_being_cut() {
    let b = draw(&open(), 30, 8);
    let all = lines(&b).join("\n");
    assert!(all.contains("4242") && all.contains("firefox"), "{all}");
}
