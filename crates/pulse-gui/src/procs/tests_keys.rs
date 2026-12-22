//! UI-008 / TC-019 through the keyboard: `/` focuses the box, letters become text there.

use eframe::egui::Key;
use pulse_core::fold::{ProcMode, SortKey};

use super::tests_rig::Rig;

// One character per event: the key map only reads single-character text as a command.
#[test]
fn slash_opens_the_search_and_letters_become_text_not_commands() {
    let mut r = Rig::new(true);
    r.load();
    r.text("/");
    r.frame(vec![]);
    assert!(!r.closed);
    r.text("f");
    r.text("q");
    assert_eq!(
        r.view.fold.filter, "fq",
        "q is text while the box has the keys"
    );
    assert!(!r.closed, "and does not quit");
    r.key(Key::Backspace);
    r.key(Key::Backspace);
    for c in ["f", "i", "r", "e"] {
        r.text(c);
    }
    assert_eq!(r.view.fold.filter, "fire");
    r.frame(vec![]);
    assert_eq!(r.rows(), ["user.slice", "app.scope", "firefox"]);
    r.key(Key::Escape);
    r.frame(vec![]);
    assert!(r.view.fold.filter.is_empty());
    assert_eq!(
        r.rows(),
        ["system.slice", "user.slice"],
        "the folds are back"
    );
    r.text("q");
    assert!(r.closed, "with the box released q quits again");
}

#[test]
fn slash_opens_a_closed_panel_and_f_and_m_act_only_on_an_open_one() {
    let mut r = Rig::new(false);
    r.text("f");
    r.text("m");
    assert_eq!(
        (r.view.fold.proc_mode, r.view.fold.sort),
        (ProcMode::Grouped, SortKey::Cpu),
        "a closed panel ignores its keys"
    );
    r.text("/");
    assert!(r.view.processes_open());
    r.key(Key::Escape);
    r.text("f");
    r.text("m");
    assert_eq!(
        (r.view.fold.proc_mode, r.view.fold.sort),
        (ProcMode::Flat, SortKey::Mem)
    );
}

// FR-019 / UI-008 / TC-019 at the default 460x720 window: the cards push the panel below the
// fold, so `/` must scroll it into view or the user types into a box they cannot see.
#[test]
fn slash_scrolls_the_panel_into_view_at_the_default_window() {
    let mut r = Rig::default_window();
    assert!(
        r.rect().top() < r.visible().bottom(),
        "the folded header starts in view, below the cards: {:?}",
        r.rect()
    );
    r.text("/");
    r.load();
    for _ in 0..3 {
        r.frame(vec![]);
    }
    let (panel, win) = (r.rect(), r.visible());
    assert!(panel.top() >= win.top(), "top {panel:?}");
    assert!(
        panel.bottom() <= win.bottom(),
        "the whole panel fits: {panel:?} in {win:?}"
    );
}

// The rows arrive with the next sample, after `/` has opened the panel: the panel then grows
// from its header to the row cap, and a reveal that ended with the opening leaves it half below
// the window.
#[test]
fn slash_keeps_the_panel_in_view_while_the_rows_arrive_and_it_grows() {
    let mut r = Rig::default_window();
    r.table_ready = false;
    r.text("/");
    for _ in 0..8 {
        r.frame(vec![]);
    }
    r.table = super::tests::table_of(40, 1);
    r.table_ready = true;
    r.load();
    for _ in 0..3 {
        r.frame(vec![]);
    }
    let (panel, win) = (r.rect(), r.visible());
    assert!(
        panel.top() >= win.top() && panel.bottom() <= win.bottom(),
        "{panel:?} in {win:?}"
    );
}

// A scroll is only applied on a frame, and egui draws none until something asks: after the rows
// arrive the reveal must ask for the frames it still needs, and stop asking once it is done.
#[test]
fn the_reveal_asks_for_the_frames_it_needs_and_then_stops_asking() {
    let mut r = Rig::default_window();
    r.table_ready = false;
    r.text("/");
    r.frame(vec![]);
    r.table = super::tests::table_of(40, 1);
    r.table_ready = true;
    r.load();
    assert!(
        r.repaint_requested(),
        "the panel just grew; the scroll needs a frame"
    );
    for _ in 0..8 {
        r.frame(vec![]);
    }
    assert!(!r.repaint_requested(), "settled: the window may go idle");
}

// Searching opens the units that hold a match, so typing makes the short panel tall; the results
// must stay in view or the user types into a list they cannot see.
#[test]
fn typing_a_search_keeps_the_grown_panel_in_view() {
    let mut r = Rig::default_window();
    r.table = super::tests::table_of(3, 10);
    r.text("/");
    r.load();
    for _ in 0..4 {
        r.frame(vec![]);
    }
    let short = r.rect().height();
    r.text("w");
    for _ in 0..4 {
        r.frame(vec![]);
    }
    let (panel, win) = (r.rect(), r.visible());
    assert!(
        panel.height() > short,
        "the match opens the units: {panel:?}"
    );
    assert!(
        panel.top() >= win.top() && panel.bottom() <= win.bottom(),
        "{panel:?} in {win:?}"
    );
}
