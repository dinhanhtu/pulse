use std::time::Instant;

use pulse_core::fold::CardId;
use pulse_scene::cards::cards;
use pulse_scene::keys::Key;
use pulse_scene::{ThemeChoice, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::scene;
use crate::app::tests::{hist, snap};
use crate::cards::card_height;
use crate::dialog::tests::Sleeper;
use crate::layout::{Layout, Want, plan};
use crate::ui::Ui;
use pulse_core::actions::ActionKind;
use pulse_core::actions::Sig;

fn lines(b: &Buffer) -> Vec<String> {
    let a = b.area;
    (0..a.height)
        .map(|y| (0..a.width).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect()
}

fn frame(ui: &Ui, cols: u16, rows: u16) -> (Buffer, Layout) {
    let models = cards(&snap(1), &hist(3), &ui.fold);
    let heights: Vec<u16> = models.iter().map(card_height).collect();
    let want = Want {
        panel_open: ui.panel_open(),
        ..Want::default()
    };
    let lay = plan(cols, rows, &heights, want);
    let mut b = Buffer::empty(Rect::new(0, 0, cols, rows));
    let pal = palette(ThemeChoice::Dark);
    scene(&mut b, &lay, ui, &models, pal, true, Instant::now());
    (b, lay)
}

#[test]
fn a_frame_has_the_cards_the_panel_head_and_the_hints_on_the_last_row() {
    let (b, lay) = frame(&Ui::new(Default::default(), false), 100, 40);
    let l = lines(&b);
    assert!(l.iter().any(|r| r.contains("CPU")), "{l:?}");
    assert!(l[usize::from(lay.panel.y)].contains("Processes"));
    assert!(l[39].contains("q quit"), "{:?}", l[39]);
}

#[test]
fn a_too_small_screen_shows_only_the_message() {
    let (b, lay) = frame(&Ui::new(Default::default(), false), 30, 10);
    assert!(lay.too_small);
    let l = lines(&b);
    assert!(l.iter().any(|r| r.contains("too small")));
    assert!(
        !l.iter()
            .any(|r| r.contains("CPU") || r.contains("Processes"))
    );
}

#[test]
fn the_focused_card_gets_a_bar_and_the_others_do_not() {
    let mut ui = Ui::new(Default::default(), false);
    ui.focus = Some(CardId::Cpu);
    let (b, lay) = frame(&ui, 100, 40);
    let s = lay.slots[0].card;
    assert_eq!(b[(s.x, s.y + 1)].symbol(), "\u{258c}");
    let other = lay.slots[1].card;
    assert_ne!(b[(other.x, other.y + 1)].symbol(), "\u{258c}");
}

#[test]
fn a_confirmation_covers_the_panel_and_leaves_the_cards_alone() {
    let mut ui = Ui::new(Default::default(), false);
    ui.fold.expanded_cards.insert(CardId::Processes);
    let (before, lay) = frame(&ui, 100, 40);
    let child = Sleeper::new();
    ui.dialog.request(
        ActionKind::Signal(Sig::Term),
        &child.subject(),
        Instant::now(),
    );
    assert!(ui.dialog.is_open());
    let (after, _) = frame(&ui, 100, 40);
    let rows = |b: &Buffer| lines(b);
    assert!(rows(&after).iter().any(|r| r.contains("Cancel")));
    let panel_top = usize::from(lay.panel.y);
    assert_eq!(rows(&after)[..panel_top], rows(&before)[..panel_top]);
    assert!(
        rows(&after)[39].starts_with(" y confirm"),
        "{:?}",
        rows(&after)[39]
    );
    ui.key(Key::Esc, &[], Instant::now());
}
