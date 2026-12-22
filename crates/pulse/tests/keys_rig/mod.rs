//! One physical key as each front end receives it, and a window and a terminal side by side.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use eframe::egui::{self, Event, Key as EKey, Modifiers, Pos2};
use pulse_core::History;
use pulse_core::Snapshot;
use pulse_core::fold::{CardId, FoldState};
use pulse_core::procs::ProcTable;
use pulse_gui::view::View;
use pulse_scene::cards::cards;
use pulse_scene::keys::Key;
use pulse_tui::input::translate as tui_key;
use pulse_tui::ui::Ui;

mod procs;

/// One physical key as each front end receives it.
pub struct Press {
    pub egui: Event,
    pub term: KeyEvent,
    pub key: Key,
}

pub fn ekey(key: EKey, m: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: m,
    }
}

pub fn tkey(code: KeyCode, m: KeyModifiers) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: m,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    }
}

pub fn press(key: Key) -> Press {
    let (n, nm) = (Modifiers::NONE, KeyModifiers::NONE);
    let (egui, term) = match key {
        Key::Up => (ekey(EKey::ArrowUp, n), tkey(KeyCode::Up, nm)),
        Key::Down => (ekey(EKey::ArrowDown, n), tkey(KeyCode::Down, nm)),
        Key::Left => (ekey(EKey::ArrowLeft, n), tkey(KeyCode::Left, nm)),
        Key::Right => (ekey(EKey::ArrowRight, n), tkey(KeyCode::Right, nm)),
        Key::Enter => (ekey(EKey::Enter, n), tkey(KeyCode::Enter, nm)),
        Key::Space => (ekey(EKey::Space, n), tkey(KeyCode::Char(' '), nm)),
        Key::Tab => (ekey(EKey::Tab, n), tkey(KeyCode::Tab, nm)),
        Key::BackTab => (
            ekey(EKey::Tab, Modifiers::SHIFT),
            tkey(KeyCode::BackTab, KeyModifiers::SHIFT),
        ),
        Key::Esc => (ekey(EKey::Escape, n), tkey(KeyCode::Esc, nm)),
        Key::Backspace => (ekey(EKey::Backspace, n), tkey(KeyCode::Backspace, nm)),
        Key::Ctrl(_) => (
            ekey(EKey::C, Modifiers::CTRL),
            tkey(KeyCode::Char('c'), KeyModifiers::CONTROL),
        ),
        Key::Char(c) => (Event::Text(c.to_string()), tkey(KeyCode::Char(c), nm)),
    };
    Press { egui, term, key }
}
pub struct Rig {
    pub ctx: egui::Context,
    pub view: View,
    pub ui: Ui,
    pub models: Vec<pulse_scene::model::CardModel>,
    pub ids: Vec<CardId>,
    pub table: Option<ProcTable>,
}

impl Rig {
    pub fn new() -> Self {
        let fold = FoldState {
            reduce_motion: true,
            ..Default::default()
        };
        let models = cards(&Snapshot::default(), &History::new(300), &fold);
        let mut ids: Vec<CardId> = models.iter().map(|m| m.id).collect();
        ids.push(CardId::Processes);
        let ctx = egui::Context::default();
        pulse_gui::style::apply(&ctx, fold.theme);
        Self {
            ctx,
            view: View::new(fold.clone()),
            ui: Ui::new(fold, false),
            models,
            ids,
            table: None,
        }
    }

    /// Sends the key to both and reports whether either asked to quit.
    pub fn send(&mut self, k: Key) {
        let p = press(k);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(420.0, 800.0),
            )),
            events: vec![p.egui],
            ..Default::default()
        };
        let (view, models) = (&mut self.view, &self.models);
        self.ctx
            .clone()
            .run_ui(input, |ui| _ = view.handle_keys(ui.ctx(), models))
            .drop_without_applying_deltas();
        let key = tui_key(p.term).expect("a key of the map");
        self.ui.key(key, &self.ids, std::time::Instant::now());
        self.resync();
    }
}
