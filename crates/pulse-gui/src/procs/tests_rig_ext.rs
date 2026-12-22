//! Rig helpers for the action tests: where text was painted, secondary clicks, the flat list.

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2};

use pulse_core::fold::ProcMode;

use super::tests_rig::Rig;

impl Rig {
    /// Centre of the first painted string that equals `text`.
    pub(super) fn at(&self, text: &str) -> Pos2 {
        let hit = self.spots.iter().find(|(t, _)| t == text);
        hit.unwrap_or_else(|| panic!("{text:?} not painted in {:?}", self.texts))
            .1
            .center()
    }

    pub(super) fn painted(&self, part: &str) -> bool {
        self.texts.iter().any(|t| t.contains(part))
    }

    pub(super) fn right_click(&mut self, at: Pos2) {
        let b = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at), b(true)]);
        self.frame(vec![b(false)]);
        self.frame(vec![]);
    }

    /// The list as one line per process, no groups, the panel the actions act on.
    pub(super) fn flat(&mut self) {
        self.view.fold.proc_mode = ProcMode::Flat;
        self.view.procs.mark_dirty();
        self.load();
    }

    /// Where the row labelled `label` is, in window coordinates.
    pub(super) fn row_at(&self, label: &str) -> Pos2 {
        let i = self.rows().iter().position(|l| l == label).expect("row");
        let y = super::layout::rows_y() + (i as f32 + 0.5) * super::layout::ROW_H;
        self.rect().min + egui::vec2(crate::cards::PAD + 60.0, y)
    }
}
