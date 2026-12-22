//! Process actions in the window (FR-020..FR-023, CT-003): what a row may do, the confirmation
//! that names it, and the result toast. The rules are the core's: this asks `Actions::request`
//! and shows what it answers, so a refusal can never differ from what the core would enforce.

use pulse_core::actions::{ActionKind, Reason, Sig};
use pulse_scene::act::{Gate, nicer};
pub use pulse_scene::act::{Subject, reason_text};

mod ui;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_menu;
#[cfg(test)]
mod tests_toast;

/// Seconds a result stays on screen.
const TOAST_SECS: f64 = 6.0;
/// One line of the row menu: enabled, or disabled with the core's reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub label: &'static str,
    pub kind: ActionKind,
    pub refusal: Option<Reason>,
}

pub struct Dialog {
    gate: Gate,
    /// The confirmation was opened since the last frame: Cancel takes the focus, so Enter never confirms.
    fresh: bool,
    toast: Option<Toast>,
}

struct Toast {
    text: String,
    /// Set the first frame it is drawn.
    born: Option<f64>,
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
            fresh: false,
            toast: None,
        }
    }

    /// False with `--read-only`: no menu, no key and no selection reaches an action (FR-023).
    pub fn enabled(&self) -> bool {
        self.gate.enabled()
    }

    pub fn is_open(&self) -> bool {
        self.gate.is_open()
    }

    /// The five entries of a row menu, each marked with the core's refusal if it would be refused.
    pub fn menu(&mut self, s: &Subject) -> Vec<Entry> {
        let renice = nicer(s.nice);
        let kinds = [
            ("Terminate", ActionKind::Signal(Sig::Term)),
            ("Kill", ActionKind::Signal(Sig::Kill)),
            ("Stop", ActionKind::Signal(Sig::Stop)),
            ("Continue", ActionKind::Signal(Sig::Cont)),
            ("Renice +5", renice),
        ];
        kinds
            .into_iter()
            .map(|(label, kind)| Entry {
                label,
                kind,
                refusal: self.gate.probe(kind, s),
            })
            .collect()
    }

    /// Opens the confirmation, or shows why the core refused (the keyboard path has no disabled
    /// entry to explain it).
    pub fn request(&mut self, kind: ActionKind, s: &Subject) {
        match self.gate.request(kind, s) {
            Ok(()) => self.fresh = true,
            Err(r) => self.say(reason_text(r).to_owned()),
        }
    }

    /// The text the confirmation shows: pid, command, owner and action (FR-021).
    pub fn describe(&self) -> Option<String> {
        self.gate.describe()
    }

    pub fn confirm(&mut self) {
        if let Some(text) = self.gate.confirm() {
            self.say(text);
        }
    }

    pub fn cancel(&mut self) {
        self.gate.cancel();
    }

    fn say(&mut self, text: String) {
        self.toast = Some(Toast { text, born: None });
    }

    pub fn toast_text(&self) -> Option<&str> {
        self.toast.as_ref().map(|t| t.text.as_str())
    }
}
