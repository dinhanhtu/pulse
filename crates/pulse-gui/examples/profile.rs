//! Where does a panel-open sample go? Times each phase in on-CPU nanoseconds
//! (/proc/thread-self/schedstat), so host load does not inflate the figures.
use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui::{self, Pos2};
use pulse_core::clock::system;
use pulse_core::fold::{CardId, FoldState, ThemeChoice};
use pulse_core::procs::cgroup::CgroupReader;
use pulse_core::procs::scan::Scanner;
use pulse_core::procs::users::UserNames;
use pulse_core::sampler::{Sampler, SamplerConfig};
use pulse_gui::glide::Glide;
use pulse_gui::view::View;
use pulse_scene::cards::cards;
use pulse_scene::procrows::proc_rows;

fn cpu_ns() -> u64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
    s.split_whitespace().next().unwrap().parse().unwrap()
}

#[derive(Default)]
struct Acc(Vec<u64>);
impl Acc {
    fn time<T>(&mut self, f: impl FnOnce() -> T) -> T {
        let a = cpu_ns();
        let r = f();
        self.0.push(cpu_ns() - a);
        r
    }
    fn show(&mut self, name: &str) {
        self.0.sort_unstable();
        let n = self.0.len();
        let mean = self.0.iter().sum::<u64>() / n as u64;
        println!(
            "{name:<22} median {:>7.2} ms  mean {:>7.2} ms  p90 {:>7.2} ms",
            self.0[n / 2] as f64 / 1e6,
            mean as f64 / 1e6,
            self.0[n * 9 / 10] as f64 / 1e6
        );
    }
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);
    let root = Path::new("/proc");
    let (mut scanner, mut cg) = (Scanner::default(), CgroupReader::default());
    let mut clock = system();
    let users = UserNames::load();
    let [
        mut scan,
        mut table,
        mut rows,
        mut sample_off,
        mut layout,
        mut tess,
    ] = std::array::from_fn::<Acc, 6, _>(|_| Acc::default());
    let mut sampler = Sampler::new(SamplerConfig::default()).unwrap();
    let mut fold = FoldState {
        reduce_motion: true,
        ..Default::default()
    };
    fold.toggle_card(CardId::Processes);
    let ctx = egui::Context::default();
    pulse_gui::style::apply(&ctx, ThemeChoice::Dark);
    let mut view = View::new(fold.clone());
    let glide = Glide::new(true);
    let mut last_table = None;
    for i in 0..n {
        std::thread::sleep(Duration::from_millis(60));
        let entries = scan.time(|| scanner.scan(root, &mut *clock));
        let t = table.time(|| cg.table(entries, Path::new("/sys/fs/cgroup"), &mut *clock));
        rows.time(|| proc_rows(&t, &view.fold, &users));
        sample_off.time(|| sampler.sample());
        let snap = sampler.latest();
        let hist = sampler.history();
        let models = cards(&snap, &hist, &view.fold);
        view.sync_procs(Some(&t), true);
        let raw = |t: f64| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            time: Some(t),
            ..Default::default()
        };
        let out = layout.time(|| {
            ctx.run_ui(raw(i as f64), |ui| {
                view.overview(ui, &models, &hist, &glide, Instant::now());
            })
        });
        let shapes = out.shapes.clone();
        let ppp = out.pixels_per_point;
        out.drop_without_applying_deltas();
        tess.time(|| ctx.tessellate(shapes, ppp));
        last_table = Some(t);
    }
    println!(
        "{n} samples; procs: {}",
        last_table.map_or(0, |t| t.entries.len())
    );
    scan.show("scan /proc");
    table.show("cgroup table");
    rows.show("proc_rows (scene)");
    sample_off.show("sampler.sample (no procs)");
    layout.show("egui layout (run_ui)");
    tess.show("egui tessellate");
}
