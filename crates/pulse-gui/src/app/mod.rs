//! The eframe application: owns the sampler, turns each snapshot into card models and draws them.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use eframe::egui;
use pulse_core::debug;
use pulse_core::procs::ProcTable;
use pulse_core::sampler::{Sampler, SamplerHandle};
use pulse_core::state::StateStore;
use pulse_core::{History, Snapshot, VisibleSet};
use pulse_scene::cards::cards;
use pulse_scene::model::CardModel;

use crate::dialog::Dialog;
use crate::frame_stats::FrameStats;
use crate::glide::Glide;
use crate::view::View;
use crate::{Config, Error};
use visible::visible_set;

/// Logic passes without a frame between them before the window counts as covered.
const UNSEEN_LIMIT: u32 = 2;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_covered;
#[cfg(test)]
mod tests_state;
#[cfg(test)]
mod tests_visible;
mod visible;

pub struct PulseApp {
    sampler: SamplerHandle,
    view: View,
    seen: u64,
    /// The last process table drawn; a snapshot repeating it is not a new scan (CT-001 1.4).
    scanned: Option<Arc<ProcTable>>,
    models: Vec<CardModel>,
    hist: Arc<History>,
    glide: Glide,
    stats: FrameStats,
    debug: bool,
    visible: VisibleSet,
    hidden: Arc<AtomicBool>,
    /// Logic passes since the last frame was drawn.
    unseen: u32,
    store: StateStore,
}

impl PulseApp {
    pub fn new(ctx: &egui::Context, cfg: Config) -> Result<Self, Error> {
        crate::style::apply(ctx, cfg.fold.theme);
        let period = cfg.sampler_config().process_period();
        let sampler = Sampler::new(cfg.sampler_config()).map_err(Error::Sampler)?;
        // The sampler wakes the ui once per snapshot; nothing polls (CT-001).
        let wake = ctx.clone();
        let hidden = Arc::new(AtomicBool::new(false));
        let skip = hidden.clone();
        let sampler = sampler.spawn(move || {
            if !skip.load(Ordering::Relaxed) {
                wake.request_repaint();
            }
        });
        let glide = Glide::new(cfg.fold.reduce_motion);
        let mut store = cfg.store;
        store.baseline(&cfg.fold);
        let mut view = View::new(cfg.fold).with_dialog(Dialog::new(cfg.read_only));
        view.set_scan_period(period);
        Ok(Self {
            hist: sampler.history(),
            sampler,
            glide,
            stats: FrameStats::default(),
            debug: cfg.debug,
            visible: VisibleSet::default(),
            hidden,
            unseen: 0,
            store,
            view,
            seen: 0,
            scanned: None,
            models: Vec::new(),
        })
    }

    pub fn titles(&self) -> impl Iterator<Item = &str> {
        self.models.iter().map(|m| m.title.as_str())
    }

    fn rebuild(&mut self, snap: &Snapshot) {
        self.models = cards(snap, &self.hist, &self.view.fold);
    }

    /// Saves the layout when the user changed a setting; a failed write is only worth a line under
    /// `--debug`, the window keeps working (FR-037).
    fn persist(&mut self) {
        if let Err(e) = self.store.sync(&self.view.fold)
            && self.debug
        {
            debug::emit("save-failed", &[("error", &e)]);
        }
    }

    /// Tells the sampler what is shown. While hidden eframe runs only `logic`, so this is also where
    /// a window learns it was covered; it then stops asking for frames and scans (BL-007, BL-008).
    pub fn sync_visibility(&mut self, ctx: &egui::Context) {
        let reported = ctx.input(|i| i.viewport().visible()) == Some(false);
        // Some compositors withhold frame callbacks from a covered window instead of reporting it
        // occluded, and eframe then runs `logic` alone. The wake stays on for that guess: it is what
        // repaints the window once it is uncovered.
        let covered = self.unseen >= UNSEEN_LIMIT;
        self.unseen = self.unseen.saturating_add(1);
        self.apply(reported, reported || covered);
    }

    fn apply(&mut self, reported: bool, hidden: bool) {
        self.hidden.store(reported, Ordering::Relaxed);
        let want = visible_set(&self.view.fold, hidden);
        if want != self.visible {
            self.visible = want;
            self.sampler.set_visible(want);
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let now = Instant::now();
        self.stats.tick(now);
        let snap = self.sampler.latest();
        let new_sample = snap.seq != self.seen;
        let new_scan = pulse_scene::scan::is_new(self.scanned.as_ref(), snap.procs.as_ref());
        self.scanned.clone_from(&snap.procs);
        if new_sample {
            self.seen = snap.seq;
            self.hist = self.sampler.history();
            self.rebuild(&snap);
            self.glide.on_sample(now);
        }
        if self.view.handle_keys(ui.ctx(), &self.models) {
            self.rebuild(&snap);
        }
        self.view.sync_procs(snap.procs.as_deref(), new_scan);
        if self
            .view
            .overview(ui, &self.models, &self.hist, &self.glide, now)
        {
            self.rebuild(&snap);
            ui.ctx().request_repaint();
        }
        self.unseen = 0;
        self.apply(false, false);
        self.persist();
        // Only a chart slides; an open text card has nothing to animate.
        let expanded = self.models.iter().any(|m| m.expanded && m.chart.is_some());
        if self.glide.repaint_after(now, expanded).is_some() {
            ui.ctx().request_repaint();
        }
    }
}

impl Drop for PulseApp {
    fn drop(&mut self) {
        if self.debug {
            let r = self.stats.report();
            let ms = |v: f32| debug::fixed(v.into(), 1);
            debug::emit(
                "frames",
                &[
                    ("drawn", &self.stats.drawn()),
                    ("measured", &r.frames),
                    ("p50_ms", &ms(r.p50_ms)),
                    ("p99_ms", &ms(r.p99_ms)),
                    ("max_ms", &ms(r.max_ms)),
                    ("dropped", &r.dropped),
                ],
            );
        }
    }
}

impl eframe::App for PulseApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.sync_visibility(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
