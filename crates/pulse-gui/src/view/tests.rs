//! UI-003 / TC-012: a card folds and expands by click and by keyboard, with a visible ring.

use eframe::egui::{self, Event, Key as EKey, Modifiers, PointerButton, Pos2};
use pulse_core::fold::{CardId, ThemeChoice};
use pulse_core::{CoreSample, CpuSample, MemSample, Snapshot};
use pulse_scene::cards::cards;

use super::*;

pub(super) struct Rig {
    pub(super) ctx: egui::Context,
    pub(super) view: View,
    hist: History,
    snap: Snapshot,
    pub(super) models: Vec<CardModel>,
}

impl Rig {
    pub(super) fn new() -> Self {
        let mut hist = History::new(300);
        let snap = Snapshot {
            seq: 1,
            cpu: CpuSample {
                total_pct: 30.0,
                per_core: vec![CoreSample::default(); 4],
                fresh: true,
            },
            mem: MemSample {
                total: 8 << 30,
                used: 3 << 30,
                available: 4 << 30,
                ..Default::default()
            },
            ..Snapshot::default()
        };
        hist.push_cycle(&snap, false);
        let ctx = egui::Context::default();
        crate::style::apply(&ctx, ThemeChoice::Dark);
        let fold = FoldState {
            reduce_motion: true,
            ..Default::default()
        };
        let models = cards(&snap, &hist, &fold);
        Self {
            ctx,
            view: View::new(fold),
            hist,
            snap,
            models,
        }
    }

    fn rebuild(&mut self) {
        self.models = cards(&self.snap, &self.hist, &self.view.fold);
    }

    /// One frame with `events`; returns (keys changed the fold, a click changed it).
    fn frame(&mut self, events: Vec<Event>) -> (bool, bool) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(420.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        let (mut keyed, mut clicked) = (false, false);
        let (view, models, hist) = (&mut self.view, &self.models, &self.hist);
        let ctx = self.ctx.clone();
        ctx.run_ui(input, |ui| {
            keyed = view.handle_keys(ui.ctx(), models);
            clicked = view.overview(ui, models, hist, &Glide::new(true), Instant::now());
        })
        .drop_without_applying_deltas();
        if keyed || clicked {
            self.rebuild();
        }
        (keyed, clicked)
    }

    fn press(&mut self, key: EKey) -> bool {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }])
        .0
    }

    fn expanded(&self, id: CardId) -> bool {
        self.view.fold.is_expanded(id)
    }
}

#[test]
fn focus_steps_wrap_and_start_at_the_ends() {
    use CardId::*;
    let ids = [Cpu, Memory, Disk];
    assert_eq!(step_focus(&ids, None, 1), Some(Cpu));
    assert_eq!(step_focus(&ids, None, -1), Some(Disk));
    assert_eq!(step_focus(&ids, Some(Disk), 1), Some(Cpu));
    assert_eq!(step_focus(&ids, Some(Cpu), -1), Some(Disk));
    assert_eq!(
        step_focus(&ids, Some(Network), 1),
        Some(Cpu),
        "unknown = none"
    );
    assert_eq!(step_focus(&[], None, 1), None);
    assert_eq!(step_focus(&[], Some(Cpu), -1), None);
}

#[test]
fn enter_and_space_toggle_the_focused_card_only() {
    let mut r = Rig::new();
    assert!(
        !r.press(EKey::Enter),
        "nothing focused yet: nothing to toggle"
    );
    r.press(EKey::ArrowDown);
    assert_eq!(r.view.focus.id, Some(CardId::Cpu));
    assert!(r.press(EKey::Enter));
    assert!(r.expanded(CardId::Cpu) && !r.expanded(CardId::Memory));
    assert!(r.press(EKey::Space));
    assert!(!r.expanded(CardId::Cpu));
    r.press(EKey::ArrowDown);
    assert!(r.press(EKey::Enter));
    assert!(r.expanded(CardId::Memory) && !r.expanded(CardId::Cpu));
}

#[test]
fn right_expands_and_left_collapses_without_toggling_back() {
    let mut r = Rig::new();
    r.press(EKey::Tab);
    assert!(r.press(EKey::ArrowRight));
    assert!(!r.press(EKey::ArrowRight), "already open: no change");
    assert!(r.expanded(CardId::Cpu));
    assert!(r.press(EKey::ArrowLeft));
    assert!(!r.press(EKey::ArrowLeft));
    assert!(!r.expanded(CardId::Cpu));
}

#[test]
fn the_ring_shows_after_keys_and_hides_after_a_click() {
    let mut r = Rig::new();
    assert!(!r.view.focus.ring);
    r.press(EKey::ArrowDown);
    assert!(r.view.focus.ring);
    // Cpu card is the top-left one: 16 px panel margin plus a few px inside.
    let at = Pos2::new(30.0, 30.0);
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    r.frame(vec![Event::PointerMoved(at), button(true)]);
    let (_, clicked) = r.frame(vec![button(false)]);
    assert!(clicked, "a click on a card changes the fold");
    assert!(r.expanded(CardId::Cpu));
    assert!(!r.view.focus.ring, "mouse use hides the ring");
    assert_eq!(
        r.view.focus.id,
        Some(CardId::Cpu),
        "but Enter now acts on it"
    );
}

#[test]
fn a_click_on_the_gap_between_cards_does_nothing() {
    let mut r = Rig::new();
    let at = Pos2::new(5.0, 5.0);
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    r.frame(vec![Event::PointerMoved(at), button(true)]);
    assert_eq!(r.frame(vec![button(false)]), (false, false));
}
