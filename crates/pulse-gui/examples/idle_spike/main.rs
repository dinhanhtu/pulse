//! Throwaway spike for risk R1: what does a window of sliding area charts cost while idle?
//! Flags: --ease-ms N (0 = step on sample), --cap-fps N, --step-collapsed, --toggle-secs N, --log-frames.
mod mesh;
mod opts;
use eframe::egui::{self, Color32};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

const POINTS: usize = 300;
const CARDS: [&str; 4] = ["CPU", "Memory", "Disk", "Network"];

use mesh::{area_mesh, wave};
use opts::{Opts, opts};

struct Spike {
    opts: Opts,
    samples: Arc<Mutex<Vec<f32>>>,
    count: Arc<AtomicU64>,
    seen: u64,
    sample_at: Instant,
    expanded: [bool; 4],
    last_toggle: Instant,
    last_frame: Instant,
    report_at: Instant,
    pass_at_report: u64,
}

impl Spike {
    fn new(ctx: egui::Context, opts: Opts) -> Self {
        let samples = Arc::new(Mutex::new(
            (0..=POINTS as u64).map(wave).collect::<Vec<_>>(),
        ));
        let count = Arc::new(AtomicU64::new(0));
        let (s, c) = (samples.clone(), count.clone());
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(1));
                let n = c.fetch_add(1, Ordering::SeqCst) + 1;
                let mut v = s.lock().unwrap();
                v.remove(0);
                v.push(wave(n + POINTS as u64));
                drop(v);
                ctx.request_repaint();
            }
        });
        let now = Instant::now();
        Self {
            opts,
            samples,
            count,
            seen: 0,
            sample_at: now,
            expanded: [false; 4],
            last_toggle: now,
            last_frame: now,
            report_at: now,
            pass_at_report: 0,
        }
    }

    fn report(&mut self, ctx: &egui::Context, now: Instant) {
        if now.duration_since(self.report_at) < Duration::from_secs(5) {
            return;
        }
        let pass = ctx.cumulative_pass_nr();
        let secs = now.duration_since(self.report_at).as_secs_f64();
        let info = ctx.input(|i| i.viewport().clone());
        eprintln!(
            "passes_per_s={:.2} visible={:?} occluded={:?} minimized={:?}",
            (pass - self.pass_at_report) as f64 / secs,
            info.visible(),
            info.occluded,
            info.minimized
        );
        self.report_at = now;
        self.pass_at_report = pass;
    }
}

impl eframe::App for Spike {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let started = Instant::now();
        let ctx = ui.ctx().clone();
        let n = self.count.load(Ordering::SeqCst);
        if n != self.seen {
            self.seen = n;
            self.sample_at = started;
        }
        if let Some(every) = self.opts.toggle
            && started.duration_since(self.last_toggle) >= every
        {
            self.last_toggle = started;
            self.expanded[0] = !self.expanded[0];
        }
        let since = started.duration_since(self.sample_at);
        // Ladder step c: with every card folded nothing eases, so no animation frames are requested.
        let wants_ease = !self.opts.step_collapsed || self.expanded.iter().any(|e| *e);
        let easing = wants_ease && !self.opts.ease.is_zero() && since < self.opts.ease;
        let progress = if easing {
            since.as_secs_f32() / self.opts.ease.as_secs_f32()
        } else {
            1.0
        };
        let slide = (1.0 - progress).powi(3);
        let values = self.samples.lock().unwrap().clone();

        for (i, name) in CARDS.iter().enumerate() {
            let id = egui::Id::unique(("card", i));
            let t = ctx.animate_bool_with_time_and_easing(
                id,
                self.expanded[i],
                0.3,
                egui::emath::easing::cubic_in_out,
            );
            ui.horizontal(|ui| {
                if ui.selectable_label(self.expanded[i], *name).clicked() {
                    self.expanded[i] = !self.expanded[i];
                }
                ui.label(format!("{:.0}%", values[POINTS] * 100.0));
            });
            let size = egui::vec2(ui.available_width(), 70.0 + 130.0 * t);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let shift = if self.opts.step_collapsed && t == 0.0 {
                0.0
            } else {
                slide
            };
            let accent = Color32::from_rgb(90, 170, 255);
            ui.painter()
                .add(egui::Shape::mesh(area_mesh(rect, &values, shift, accent)));
            if t > 0.01 {
                for (row, v) in values.iter().take(6).enumerate() {
                    ui.label(format!("detail row {row}: {v:.3}"));
                }
            }
            ui.add_space(8.0);
        }
        if easing {
            match self.opts.cap {
                Some(cap) => ctx.request_repaint_after(cap),
                None => ctx.request_repaint(),
            }
        }
        // frame_ms is the period between consecutive animation frames; idle gaps are not frames.
        let period = started.duration_since(self.last_frame);
        self.last_frame = started;
        if self.opts.log_frames && period < Duration::from_millis(250) {
            eprintln!(
                "frame_ms={:.3} ui_ms={:.3}",
                period.as_secs_f64() * 1000.0,
                started.elapsed().as_secs_f64() * 1000.0
            );
        }
        self.report(&ctx, started);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 900.0])
            .with_title("pulse idle spike"),
        ..Default::default()
    };
    eframe::run_native(
        "pulse-idle-spike",
        options,
        Box::new(|cc| Ok(Box::new(Spike::new(cc.egui_ctx.clone(), opts())))),
    )
}
