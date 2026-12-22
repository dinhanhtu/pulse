//! UI-009 / UI-010: the confirmation, the refusals and the result, against the real core and
//! throwaway children this file spawns itself. Nothing here signals any other process.

use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use pulse_core::actions::{Reason, Sig};
use pulse_core::procs::scan::identity;
use pulse_scene::act::reason_text;

use super::*;

/// A `sleep 600` that never outlives the test.
pub(crate) struct Sleeper(Child);

impl Sleeper {
    pub(crate) fn new() -> Self {
        let c = Command::new("sleep")
            .arg("600")
            .stdout(Stdio::null())
            .spawn()
            .expect("sleep");
        Self(c)
    }

    pub(crate) fn subject(&self) -> Subject {
        let pid = self.0.id();
        let (start_ticks, nice) = identity(Path::new("/proc"), pid).expect("alive");
        let uid = std::fs::metadata("/proc/self").expect("self").uid();
        Subject {
            pid,
            start_ticks,
            uid,
            nice,
            name: "sleep".into(),
        }
    }

    pub(crate) fn pid(&self) -> u32 {
        self.0.id()
    }

    pub(crate) fn alive(&mut self) -> bool {
        self.0.try_wait().expect("wait").is_none()
    }

    /// The signal that ended it; gives up after 5 s instead of hanging the run.
    pub(crate) fn killed_by(&mut self) -> Option<i32> {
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

fn term() -> ActionKind {
    ActionKind::Signal(Sig::Term)
}

fn key(d: &mut Dialog, k: Key, now: Instant) {
    d.key(k, now);
}

#[test]
fn a_request_names_the_pid_the_command_and_the_action_and_sends_nothing() {
    let (mut d, mut s) = (Dialog::new(false), Sleeper::new());
    d.request(term(), &s.subject(), Instant::now());
    let text = d.describe().expect("a confirmation is open");
    for part in ["TERM", &format!("pid {}", s.0.id()), "(sleep)"] {
        assert!(text.contains(part), "{part:?} missing from {text:?}");
    }
    assert!(d.is_open() && s.alive());
}

#[test]
fn the_dialog_opens_on_cancel_so_enter_alone_never_confirms() {
    let (mut d, mut s, now) = (Dialog::new(false), Sleeper::new(), Instant::now());
    d.request(term(), &s.subject(), now);
    assert!(!d.on_confirm());
    key(&mut d, Key::Enter, now);
    assert!(!d.is_open() && s.alive(), "Enter on Cancel cancels");
}

#[test]
fn moving_to_the_action_button_and_pressing_enter_sends_the_signal_once() {
    let (mut d, mut s, now) = (Dialog::new(false), Sleeper::new(), Instant::now());
    d.request(term(), &s.subject(), now);
    key(&mut d, Key::Right, now);
    assert!(d.on_confirm());
    key(&mut d, Key::Enter, now);
    assert_eq!(s.killed_by(), Some(15));
    assert!(!d.is_open());
    let toast = d.toast(now).expect("the result is shown");
    assert!(toast.starts_with("Done") && toast.contains("TERM"));
}

#[test]
fn y_confirms_and_esc_or_n_cancel() {
    let now = Instant::now();
    for (k, kills) in [
        (Key::Char('y'), true),
        (Key::Esc, false),
        (Key::Char('n'), false),
    ] {
        let (mut d, mut s) = (Dialog::new(false), Sleeper::new());
        d.request(term(), &s.subject(), now);
        key(&mut d, k, now);
        assert!(!d.is_open());
        if kills {
            assert_eq!(s.killed_by(), Some(15), "{k:?}");
        } else {
            assert!(s.alive(), "{k:?} must not signal");
        }
    }
}

#[test]
fn an_open_dialog_swallows_every_other_key() {
    let (mut d, s, now) = (Dialog::new(false), Sleeper::new(), Instant::now());
    d.request(term(), &s.subject(), now);
    for k in [Key::Char('x'), Key::Down, Key::Char('q'), Key::Char('/')] {
        assert!(d.key(k, now), "{k:?} consumed");
        assert!(d.is_open());
    }
    let closed = Dialog::new(false);
    assert!(!closed.is_open());
}

#[test]
fn a_refusal_is_said_in_the_toast_and_opens_nothing() {
    let now = Instant::now();
    let mut d = Dialog::with_identity(false, 99, 1000);
    let init = Subject {
        pid: 1,
        start_ticks: 1,
        uid: 1000,
        nice: 0,
        name: "init".into(),
    };
    d.request(term(), &init, now);
    assert!(!d.is_open());
    assert_eq!(d.toast(now), Some(reason_text(Reason::IsInit)));
}

#[test]
fn read_only_has_no_entry_point() {
    let (mut d, s, now) = (Dialog::new(true), Sleeper::new(), Instant::now());
    assert!(!d.enabled());
    d.request(term(), &s.subject(), now);
    assert!(!d.is_open());
    assert_eq!(d.toast(now), Some(reason_text(Reason::ReadOnly)));
}

#[test]
fn a_result_stays_six_seconds() {
    let (mut d, s, t0) = (Dialog::new(false), Sleeper::new(), Instant::now());
    d.request(term(), &s.subject(), t0);
    key(&mut d, Key::Char('y'), t0);
    assert!(d.toast(t0 + Duration::from_secs(5)).is_some());
    assert!(d.toast(t0 + Duration::from_secs(6)).is_none());
    assert_eq!(d.toast_due(t0), Some(t0 + Duration::from_secs(6)));
}

#[test]
fn a_process_that_exited_before_confirm_is_reported_not_signalled() {
    let (mut d, mut s, now) = (Dialog::new(false), Sleeper::new(), Instant::now());
    let sub = s.subject();
    s.0.kill().expect("kill");
    s.0.wait().expect("wait");
    d.request(term(), &sub, now);
    key(&mut d, Key::Char('y'), now);
    let gone = [
        reason_text(Reason::Gone),
        reason_text(Reason::IdentityChanged),
    ];
    assert!(
        gone.iter()
            .any(|g| d.toast(now).is_some_and(|t| t.contains(g)))
    );
}
