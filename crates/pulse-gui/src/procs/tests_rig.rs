//! A frame-by-frame driver of the real view: typed keys, clicks, a fake clock and the painted text.

use std::time::Instant;

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2};
use pulse_core::History;
use pulse_core::fold::{CardId, FoldState, ThemeChoice};
use pulse_scene::model::CardModel;

use super::tests::table;
use super::*;
use crate::dialog::Dialog;
use crate::glide::Glide;
use crate::view::View;

pub(super) struct Rig {
    ctx: egui::Context,
    pub(super) view: View,
    hist: History,
    pub(super) closed: bool,
    models: Vec<CardModel>,
    screen: egui::Vec2,
    /// Fake time: egui animates a scroll by the clock, and frames here run microseconds apart.
    clock: f64,
    pub(super) table: ProcTable,
    /// False until the first scan arrives: the panel has no table while it waits for one.
    pub(super) table_ready: bool,
    /// Every string the last frame painted.
    pub(super) texts: Vec<String>,
    /// The same strings with where they were painted.
    pub(super) spots: Vec<(String, egui::Rect)>,
    /// The ink each painted string ends up in: a placeholder colour takes the painter's fallback.
    pub(super) inks: Vec<(String, egui::Color32)>,
}

impl Rig {
    pub(super) fn new(open: bool) -> Self {
        Self::with_dialog(open, Dialog::with_identity(false, 999_999, 1000))
    }

    /// The fixture processes belong to uid 1000; `dialog` decides who the user is.
    pub(super) fn with_dialog(open: bool, dialog: Dialog) -> Self {
        let ctx = egui::Context::default();
        crate::style::apply(&ctx, ThemeChoice::Dark);
        let mut fold = FoldState {
            reduce_motion: true,
            ..Default::default()
        };
        if open {
            fold.toggle_card(CardId::Processes);
        }
        let mut r = Self {
            ctx,
            view: View::new(fold).with_dialog(dialog),
            hist: History::new(300),
            closed: false,
            models: Vec::new(),
            screen: egui::vec2(420.0, 800.0),
            clock: 0.0,
            table: table(),
            table_ready: true,
            texts: Vec::new(),
            spots: Vec::new(),
            inks: Vec::new(),
        };
        r.frame(vec![]);
        r
    }

    /// One frame; returns whether the window was asked to close.
    pub(super) fn frame(&mut self, events: Vec<Event>) -> bool {
        self.clock += 0.25;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, self.screen)),
            events,
            time: Some(self.clock),
            ..Default::default()
        };
        let (view, hist, models) = (&mut self.view, &self.hist, &self.models);
        let table = &self.table;
        let open = view.processes_open() && self.table_ready;
        let ctx = self.ctx.clone();
        let out = ctx.run_ui(input, |ui| {
            view.handle_keys(ui.ctx(), models);
            view.sync_procs(open.then_some(table), false);
            view.overview(ui, models, hist, &Glide::new(true), Instant::now());
        });
        let cmds = &out.viewport_output[&egui::ViewportId::ROOT].commands;
        let close = cmds.contains(&egui::ViewportCommand::Close);
        self.spots = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let text: String = t.galley.rows.iter().map(|r| r.text()).collect();
                    Some((text, t.galley.rect.translate(t.pos.to_vec2())))
                }
                _ => None,
            })
            .collect();
        self.texts = self.spots.iter().map(|(t, _)| t.clone()).collect();
        self.inks = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let text: String = t.galley.rows.iter().map(|r| r.text()).collect();
                    let own = t.galley.job.sections.first().map(|s| s.format.color);
                    let ink = own.filter(|c| *c != egui::Color32::PLACEHOLDER);
                    Some((text, ink.unwrap_or(t.fallback_color)))
                }
                _ => None,
            })
            .collect();
        out.drop_without_applying_deltas();
        self.closed |= close;
        close
    }

    /// The default 460x720 window with the six folded cards above the panel.
    pub(super) fn default_window() -> Self {
        let mut r = Self::new(false);
        r.screen = egui::vec2(460.0, 720.0);
        let card = |id| CardModel {
            id,
            title: format!("{id:?}"),
            value: "1".into(),
            subtitle: String::new(),
            accent: pulse_core::theme::Token::AccentCpu,
            chart: None,
            detail: Vec::new(),
            expanded: false,
        };
        let ids = [CardId::Cpu, CardId::Memory, CardId::Disk, CardId::Network];
        r.models = ids
            .into_iter()
            .chain([CardId::Temperature, CardId::Battery])
            .map(card)
            .collect();
        r.frame(vec![]);
        r
    }

    /// Whether the last frame asked egui for another one.
    pub(super) fn repaint_requested(&self) -> bool {
        self.ctx.requested_repaint_last_pass()
    }

    pub(super) fn visible(&self) -> Rect {
        Rect::from_min_size(Pos2::ZERO, self.screen)
    }

    pub(super) fn rect(&self) -> Rect {
        self.view.procs.rect.expect("drawn")
    }

    pub(super) fn rows(&self) -> Vec<String> {
        self.view
            .procs
            .rows
            .iter()
            .map(|r| r.label.clone())
            .collect()
    }

    pub(super) fn click(&mut self, at: Pos2) {
        let b = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at), b(true)]);
        self.frame(vec![b(false)]);
        self.frame(vec![]);
    }

    pub(super) fn text(&mut self, s: &str) {
        self.frame(vec![Event::Text(s.into())]);
    }

    pub(super) fn key(&mut self, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    /// Opens the panel with the first table, as the sampler would deliver it.
    pub(super) fn load(&mut self) {
        self.view.sync_procs(Some(&self.table), true);
        self.frame(vec![]);
    }
}
