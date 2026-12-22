//! Process actions in the terminal (FR-020..FR-023, CT-003): the confirmation that names the
//! process and the action, and the result line. The rules are the core's, through the shared
//! `Gate`, so a refusal can never differ from the window's.

use std::time::{Duration, Instant};

use pulse_core::actions::ActionKind;
use pulse_scene::act::{Gate, Subject, reason_text, verb};
use pulse_scene::keys::Key;

pub mod paint;

/// How long a result stays on screen.
const TOAST: Duration = Duration::from_secs(6);

pub struct Dialog {
    gate: Gate,
    kind: Option<ActionKind>,
    /// Which button has the focus. It opens on Cancel, so Enter alone never confirms.
    on_confirm: bool,
    toast: Option<(String, Instant)>,
}

impl Dialog {
    pub fn new(read_only: bool) -> Self {
        Self::from_gate(Gate::new(read_only))
    }

    pub fn with_identity(read_only: bool, self_pid: u32, uid: u32) -> Self {
        Self::from_gate(Gate::with_identity(read_only, self_pid, uid))
    }

    fn from_gate(gate: Gate) -> Self {
        Self {
            gate,
            kind: None,
            on_confirm: false,
            toast: None,
        }
    }

    /// False with `--read-only`: there is no key that starts an action (FR-023).
    pub fn enabled(&self) -> bool {
        self.gate.enabled()
    }

    pub fn is_open(&self) -> bool {
        self.gate.is_open()
    }

    pub fn on_confirm(&self) -> bool {
        self.on_confirm
    }

    /// Opens the confirmation, or says why not in the result line. Nothing is sent yet.
    pub fn request(&mut self, kind: ActionKind, s: &Subject, now: Instant) {
        match self.gate.request(kind, s) {
            Ok(()) => (self.kind, self.on_confirm) = (Some(kind), false),
            Err(r) => self.toast = Some((reason_text(r).to_owned(), now + TOAST)),
        }
    }

    /// A result line without a confirmation, for a key that had nothing to act on.
    pub fn say(&mut self, text: &str, now: Instant) {
        self.toast = Some((text.to_owned(), now + TOAST));
    }

    pub fn describe(&self) -> Option<String> {
        self.gate.describe()
    }

    /// What the action button says: the action, not "OK".
    pub fn verb(&self) -> &'static str {
        self.kind.map_or("", verb)
    }

    /// While the box is open it owns every key; true when the key was consumed.
    pub fn key(&mut self, key: Key, now: Instant) -> bool {
        if !self.is_open() {
            return false;
        }
        match key {
            Key::Esc | Key::Char('n') => self.gate.cancel(),
            Key::Char('y') => self.confirm(now),
            Key::Enter if self.on_confirm => self.confirm(now),
            Key::Enter => self.gate.cancel(),
            Key::Left | Key::Right | Key::Tab | Key::BackTab | Key::Char('h' | 'l') => {
                self.on_confirm = !self.on_confirm;
            }
            _ => {}
        }
        true
    }

    fn confirm(&mut self, now: Instant) {
        if let Some(text) = self.gate.confirm() {
            self.toast = Some((text, now + TOAST));
        }
    }

    pub fn toast(&self, now: Instant) -> Option<&str> {
        let (text, until) = self.toast.as_ref()?;
        (now < *until).then_some(text.as_str())
    }

    /// When the result line goes away, so the loop wakes to redraw without it.
    pub fn toast_due(&self, now: Instant) -> Option<Instant> {
        self.toast.as_ref().map(|t| t.1).filter(|&u| u > now)
    }
}

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod tests_paint;
