//! QA-021 / TC-012: a process can be picked and acted on without a pointer. Up and Down (or `k`
//! and `j`) walk the rows while the process panel has the focus; elsewhere they move between cards.

use eframe::egui::Key;

use super::tests_rig::Rig;

/// A window whose process panel is open, flat, and holds the focus.
fn focused() -> Rig {
    let mut r = Rig::new(true);
    r.flat();
    r.text("/");
    r.key(Key::Escape);
    r
}

fn picked(r: &Rig) -> Option<String> {
    r.view.procs.selected_subject().map(|s| s.name)
}

#[test]
fn the_arrows_walk_the_rows_of_the_focused_process_panel() {
    let mut r = focused();
    assert_eq!(picked(&r), None, "nothing is picked until a key picks it");
    r.key(Key::ArrowDown);
    assert_eq!(picked(&r).as_deref(), Some("nginx-worker"));
    r.key(Key::ArrowDown);
    assert_eq!(picked(&r).as_deref(), Some("nginx"));
    r.key(Key::ArrowUp);
    assert_eq!(picked(&r).as_deref(), Some("nginx-worker"));
    r.text("j");
    assert_eq!(picked(&r).as_deref(), Some("nginx"), "j is down");
    r.text("k");
    assert_eq!(picked(&r).as_deref(), Some("nginx-worker"), "k is up");
}

#[test]
fn a_picked_row_takes_an_action_key_and_names_the_process_in_the_confirmation() {
    let mut r = focused();
    r.key(Key::ArrowDown);
    r.key(Key::ArrowDown);
    r.text("r");
    r.frame(vec![]);
    assert!(r.view.dialog.is_open());
    assert!(r.painted("set nice 5 on pid 2"), "{:?}", r.texts);
    r.key(Key::Escape);
    assert!(!r.view.dialog.is_open(), "Esc cancels and sends nothing");
}

#[test]
fn past_the_last_row_the_focus_moves_on_and_the_pick_stays() {
    let mut r = focused();
    for _ in 0..4 {
        r.key(Key::ArrowDown);
    }
    assert_eq!(picked(&r).as_deref(), Some("sshd"), "the last row");
    r.key(Key::ArrowDown);
    assert_eq!(picked(&r).as_deref(), Some("sshd"));
    r.key(Key::ArrowDown);
    assert_eq!(
        picked(&r).as_deref(),
        Some("sshd"),
        "the focus has left the panel, so the arrows no longer pick rows"
    );
}

#[test]
fn on_a_card_the_arrows_pick_no_row() {
    let mut r = focused();
    r.key(Key::Tab);
    r.key(Key::ArrowDown);
    assert_eq!(picked(&r), None);
}
