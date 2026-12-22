//! QA-010 / TC-021 / TC-022: the process actions against the live system, on `sleep 600`
//! children this file spawns itself. The refusal cases only ever REQUEST an action on pid 1 and
//! on a root-owned process; nothing is confirmed there, and the final test checks both untouched.

use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use pulse_core::VisibleSet;
use pulse_core::actions::{ActionKind, Reason, Sig};
use pulse_core::procs::ProcessEntry;
use pulse_core::procs::scan::identity;
use pulse_core::sampler::{Sampler, SamplerConfig};
use pulse_gui::dialog::{Dialog, Subject, reason_text};

struct Sleeper(Child);

impl Sleeper {
    fn new() -> Self {
        Self(
            Command::new("sleep")
                .arg("600")
                .stdout(Stdio::null())
                .spawn()
                .expect("sleep"),
        )
    }

    fn pid(&self) -> u32 {
        self.0.id()
    }

    fn ended_by(&mut self) -> Option<i32> {
        for _ in 0..100 {
            if let Some(st) = self.0.try_wait().expect("wait") {
                return st.signal();
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        None
    }
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn my_uid() -> u32 {
    std::fs::metadata("/proc/self").expect("self").uid()
}

/// What the window would hold: a real scan, so uid, start time and nice are the system's.
fn scan() -> Vec<ProcessEntry> {
    let mut s = Sampler::new(SamplerConfig::default()).expect("sampler");
    s.set_visible(VisibleSet {
        processes: true,
        ..VisibleSet::default()
    });
    s.sample();
    std::thread::sleep(Duration::from_millis(300));
    let snap = s.sample();
    let table = snap.procs.as_deref();
    table
        .expect("a table while the panel is visible")
        .entries
        .clone()
}

fn subject_of(pid: u32) -> Subject {
    let e = scan().into_iter().find(|e| e.pid == pid).expect("scanned");
    Subject {
        pid,
        start_ticks: e.start_ticks,
        uid: e.uid,
        nice: e.nice,
        name: e.name,
    }
}

fn term() -> ActionKind {
    ActionKind::Signal(Sig::Term)
}

#[test]
fn term_waits_for_confirm_then_ends_the_sleeper_and_says_so() {
    let mut s = Sleeper::new();
    let sub = subject_of(s.pid());
    let mut d = Dialog::new(false);
    d.request(term(), &sub);
    let text = d.describe().expect("confirmation");
    assert!(
        text.contains(&format!("pid {}", s.pid())) && text.contains("(sleep)"),
        "{text}"
    );
    assert!(s.0.try_wait().unwrap().is_none(), "alive until confirmed");
    d.confirm();
    assert_eq!(s.ended_by(), Some(15));
    assert!(
        d.toast_text().is_some_and(|t| t.starts_with("Done")),
        "{:?}",
        d.toast_text()
    );
}

#[test]
fn renice_plus_five_raises_the_nice_value_of_the_sleeper() {
    let s = Sleeper::new();
    let sub = subject_of(s.pid());
    let mut d = Dialog::new(false);
    let kind = pulse_scene::act::nicer(sub.nice);
    assert_eq!(kind, ActionKind::Renice(sub.nice + 5));
    d.request(kind, &sub);
    d.confirm();
    let now = identity(Path::new("/proc"), s.pid()).expect("alive").1;
    assert_eq!(now, sub.nice + 5);
    assert!(d.toast_text().is_some_and(|t| t.starts_with("Done")));
}

#[test]
fn pid_1_and_a_root_owned_process_are_refused_with_their_reasons() {
    if my_uid() == 0 {
        eprintln!("skipped: running as root, no process is foreign");
        return;
    }
    let all = scan();
    let one = all.iter().find(|e| e.pid == 1).expect("pid 1");
    let root = all
        .iter()
        .find(|e| e.uid == 0 && e.pid != 1 && e.pid != std::process::id())
        .expect("another root-owned process");
    let mut d = Dialog::new(false);
    for (e, why) in [(one, Reason::IsInit), (root, Reason::NotOwner)] {
        let sub = Subject {
            pid: e.pid,
            start_ticks: e.start_ticks,
            uid: e.uid,
            nice: e.nice,
            name: e.name.clone(),
        };
        let menu = d.menu(&sub);
        assert!(
            menu.iter().all(|m| m.refusal == Some(why)),
            "{why:?} {menu:?}"
        );
        d.request(term(), &sub);
        assert!(!d.is_open(), "no confirmation can be reached for {why:?}");
        assert_eq!(d.toast_text(), Some(reason_text(why)));
        assert_eq!(
            identity(Path::new("/proc"), e.pid).map(|i| i.0),
            Some(e.start_ticks)
        );
    }
}

#[test]
fn pulse_itself_is_refused() {
    let me = Subject {
        pid: std::process::id(),
        start_ticks: 1,
        uid: my_uid(),
        nice: 0,
        name: "pulse".into(),
    };
    let mut d = Dialog::new(false);
    d.request(term(), &me);
    assert_eq!(d.toast_text(), Some(reason_text(Reason::IsSelf)));
}

#[test]
fn read_only_refuses_everything_and_leaves_the_sleeper_alone() {
    let mut s = Sleeper::new();
    let sub = subject_of(s.pid());
    let mut d = Dialog::new(true);
    assert!(!d.enabled());
    assert!(
        d.menu(&sub)
            .iter()
            .all(|m| m.refusal == Some(Reason::ReadOnly))
    );
    for kind in [
        term(),
        ActionKind::Signal(Sig::Kill),
        pulse_scene::act::nicer(sub.nice),
    ] {
        d.request(kind, &sub);
        assert!(!d.is_open());
        assert_eq!(d.toast_text(), Some(reason_text(Reason::ReadOnly)));
    }
    d.confirm();
    assert!(s.0.try_wait().unwrap().is_none(), "still running");
    assert_eq!(
        identity(Path::new("/proc"), s.pid()).map(|i| i.1),
        Some(sub.nice)
    );
}
