//! UI-009 / UI-010 / TC-021 / TC-022: the confirmation, the refusals and the result, against the
//! real core and throwaway children this file spawns itself. Nothing here signals any other process.

use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use pulse_core::procs::scan::identity;
use pulse_core::procs::users::UserNames;

use super::*;

/// A `sleep 600` that never outlives the test.
struct Sleeper(Child);

impl Sleeper {
    fn new() -> Self {
        let c = Command::new("sleep")
            .arg("600")
            .stdout(Stdio::null())
            .spawn()
            .expect("sleep");
        Self(c)
    }

    fn subject(&self) -> Subject {
        let pid = self.0.id();
        let (start_ticks, nice) = identity(Path::new("/proc"), pid).expect("alive");
        Subject {
            pid,
            start_ticks,
            uid: my_uid(),
            nice,
            name: "sleep".into(),
        }
    }

    fn alive(&mut self) -> bool {
        self.0.try_wait().expect("wait").is_none()
    }

    /// The signal that ended it; gives up after 5 s instead of hanging the run.
    fn killed_by(&mut self) -> Option<i32> {
        for _ in 0..100 {
            if let Some(st) = self.0.try_wait().expect("wait") {
                return st.signal();
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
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

pub(super) fn my_uid() -> u32 {
    std::fs::metadata("/proc/self").expect("self").uid()
}

pub(super) fn term() -> ActionKind {
    ActionKind::Signal(Sig::Term)
}

/// A subject that does not name a live process: only for requests that are refused or cancelled.
pub(super) fn fake(pid: u32, uid: u32, nice: i32) -> Subject {
    Subject {
        pid,
        start_ticks: 1,
        uid,
        nice,
        name: "fake".into(),
    }
}

#[test]
fn a_request_names_pid_command_owner_and_action_and_sends_nothing() {
    let mut d = Dialog::new(false);
    let mut s = Sleeper::new();
    d.request(term(), &s.subject());
    let text = d.describe().expect("a confirmation is open");
    let owner = UserNames::load().name(my_uid());
    for part in ["TERM", &format!("pid {}", s.0.id()), "(sleep)", &owner] {
        assert!(text.contains(part), "{part:?} missing from {text:?}");
    }
    assert!(d.is_open() && s.alive(), "nothing happens before confirm");
}

#[test]
fn cancel_sends_nothing_and_confirm_sends_the_signal_once() {
    let mut d = Dialog::new(false);
    let mut s = Sleeper::new();
    d.request(term(), &s.subject());
    d.cancel();
    assert!(!d.is_open() && s.alive());
    d.confirm();
    assert!(s.alive(), "a cancelled confirmation is spent");
    d.request(term(), &s.subject());
    d.confirm();
    assert_eq!(s.killed_by(), Some(15));
    let toast = d.toast_text().expect("the result is shown");
    assert!(toast.contains("TERM") && toast.contains(&s.0.id().to_string()));
    assert!(!d.is_open());
}

#[test]
fn renice_raises_the_nice_value_after_confirm() {
    let mut d = Dialog::new(false);
    let s = Sleeper::new();
    let sub = s.subject();
    let entries = d.menu(&sub);
    let renice = entries.last().expect("renice entry").kind;
    assert_eq!(renice, ActionKind::Renice(sub.nice + 5));
    d.request(renice, &sub);
    d.confirm();
    let now = identity(Path::new("/proc"), sub.pid).expect("alive").1;
    assert_eq!(now, sub.nice + 5);
    assert!(d.toast_text().is_some_and(|t| t.contains("nice")));
}

#[test]
fn a_second_request_is_refused_and_the_open_one_is_kept() {
    let mut d = Dialog::new(false);
    let s = Sleeper::new();
    d.request(term(), &s.subject());
    let first = d.describe();
    d.request(ActionKind::Signal(Sig::Kill), &s.subject());
    assert_eq!(d.describe(), first);
    assert_eq!(d.toast_text(), Some(reason_text(Reason::Busy)));
}

#[test]
fn a_process_that_exited_before_confirm_is_reported_not_signalled() {
    let mut d = Dialog::new(false);
    let mut s = Sleeper::new();
    let sub = s.subject();
    s.0.kill().expect("kill");
    s.0.wait().expect("wait");
    d.request(term(), &sub);
    d.confirm();
    let gone = [
        reason_text(Reason::Gone),
        reason_text(Reason::IdentityChanged),
    ];
    assert!(
        gone.iter()
            .any(|g| d.toast_text().is_some_and(|t| t.contains(g)))
    );
}
