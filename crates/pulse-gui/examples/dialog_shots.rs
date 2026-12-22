//! Pictures of the process actions (UI-009, UI-010): the row menu, the confirmation, the toast,
//! the disabled entries and the read-only window, drawn offscreen from a real scan.
//! Only the `sleep` child started here is ever confirmed, and only after the dialog text names
//! its pid. usage: cargo run -p pulse-gui --example dialog_shots -- <out-dir>
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};
use pulse_core::VisibleSet;
use pulse_core::fold::{CardId, FoldState, ThemeChoice};
use pulse_core::sampler::{Sampler, SamplerConfig};
use pulse_gui::dialog::Dialog;
use pulse_gui::offscreen::Session;
use pulse_gui::view::View;
use pulse_scene::cards::cards;

const UNIQ: &str = "600.7391";
type Spots = Vec<(String, Rect)>;

struct Shoot {
    s: Session,
    view: View,
    out: PathBuf,
    sampler: Sampler,
    spots: Spots,
}

impl Shoot {
    fn new(out: &Path, dialog: Dialog) -> Self {
        let fold = FoldState {
            reduce_motion: true,
            ..Default::default()
        };
        let mut view = View::new(fold).with_dialog(dialog);
        view.fold.toggle_card(CardId::Processes);
        let mut sampler = Sampler::new(SamplerConfig::default()).expect("sampler");
        sampler.set_visible(VisibleSet {
            processes: true,
            ..VisibleSet::default()
        });
        sampler.sample();
        std::thread::sleep(Duration::from_millis(600));
        sampler.sample();
        let s = Session::new(ThemeChoice::Dark, (460, 1000)).expect("offscreen");
        let mut me = Self {
            s,
            view,
            out: out.to_path_buf(),
            sampler,
            spots: Vec::new(),
        };
        me.frame(vec![]);
        me
    }

    fn frame(&mut self, ev: Vec<Event>) {
        let snap = self.sampler.latest();
        let hist = self.sampler.history();
        let models = cards(&snap, &hist, &self.view.fold);
        self.view.sync_procs(snap.procs.as_deref(), false);
        self.spots = self.s.frame(&mut self.view, &models, &hist, ev);
    }

    fn settle(&mut self) {
        for _ in 0..3 {
            self.frame(vec![]);
        }
    }

    fn at(&self, part: &str) -> Option<Pos2> {
        self.spots
            .iter()
            .find(|(t, _)| t.contains(part))
            .map(|(_, r)| r.center())
    }

    fn exact(&self, text: &str) -> Option<Pos2> {
        self.spots
            .iter()
            .find(|(t, _)| t == text)
            .map(|(_, r)| r.center())
    }

    fn click(&mut self, at: Pos2, button: PointerButton) {
        let b = |pressed| Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at), b(true)]);
        self.frame(vec![b(false)]);
        self.settle();
    }

    fn key(&mut self, key: Key) {
        let ev = Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![ev]);
        self.settle();
    }

    fn text(&mut self, t: &str) {
        self.frame(vec![Event::Text(t.into())]);
        self.settle();
    }

    fn shot(&mut self, name: &str) {
        let path = self.out.join(format!("{name}.png"));
        self.s.image().write_png(&path).expect("png");
        println!(
            "{} <- {}",
            path.display(),
            self.spots
                .iter()
                .map(|s| s.0.as_str())
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }

    /// The list narrowed to the rows whose command contains `filter`.
    fn filter(&mut self, filter: &str) {
        self.settle();
        self.text("/");
        self.text(filter);
    }
}

fn spawn() -> Child {
    Command::new("sleep")
        .arg(UNIQ)
        .stdout(Stdio::null())
        .spawn()
        .expect("sleep")
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("out dir"));
    let mut sleeper = spawn();
    let pid = sleeper.id();
    let row = format!("sleep  {pid}");

    let mut w = Shoot::new(&out, Dialog::new(false));
    w.filter("7391");
    let at = w.at(&row).expect("the sleeper's row");
    w.click(at, PointerButton::Secondary);
    w.shot("menu");
    w.key(Key::Escape);
    w.click(at, PointerButton::Primary);
    w.shot("selected");
    w.text("x");
    assert!(
        w.at(&format!("pid {pid} (sleep)")).is_some(),
        "the dialog must name the sleeper"
    );
    w.shot("confirm");
    let ok = w.at("Terminate").expect("verb button");
    w.click(ok, PointerButton::Primary);
    w.shot("toast");
    let ended = sleeper.wait().expect("wait");
    println!("sleeper ended: {ended:?}");

    // Pid 1 is only ever shown the menu for; no entry is clicked.
    let mut w = Shoot::new(&out, Dialog::new(false));
    w.filter("switched-root");
    let at = w.exact("systemd  1").expect("pid 1's row");
    w.click(at, PointerButton::Secondary);
    w.shot("refused-init");

    // A root-owned service: the same menu, disabled for another reason.
    let mut w = Shoot::new(&out, Dialog::new(false));
    w.filter("systemd-journald");
    let at = w.at("systemd-journal  ").expect("journald's row");
    w.click(at, PointerButton::Secondary);
    w.shot("refused-owner");

    let mut other = spawn();
    let row = format!("sleep  {}", other.id());
    let mut w = Shoot::new(&out, Dialog::new(true));
    w.filter("7391");
    let at = w.at(&row).expect("the sleeper's row");
    w.click(at, PointerButton::Secondary);
    w.text("x");
    w.shot("read-only");
    other.kill().expect("kill");
    other.wait().expect("wait");
}
