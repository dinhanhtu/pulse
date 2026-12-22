//! CT-003 against a real child process (TC-021, TC-023): only `confirm` acts, identity is re-checked.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command};

use pulse_core::actions::{ActionKind, ActionOutcome, Actions, Reason, Sig};
use pulse_core::procs::ProcessEntry;
use pulse_core::procs::scan::{Scanner, identity};

struct Sleeper(Child);

impl Sleeper {
    fn start() -> Self {
        Self(
            Command::new("sleep")
                .arg("600")
                .spawn()
                .expect("spawn sleep"),
        )
    }

    fn pid(&self) -> u32 {
        self.0.id()
    }

    fn entry(&self) -> ProcessEntry {
        let all = Scanner::default().scan(Path::new("/proc"), &mut std::time::Instant::now);
        all.into_iter()
            .find(|e| e.pid == self.pid())
            .expect("child in scan")
    }

    fn alive(&mut self) -> bool {
        self.0.try_wait().unwrap().is_none()
    }
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn actions() -> Actions {
    Actions::new(
        false,
        std::process::id(),
        rustix::process::getuid().as_raw(),
    )
}

#[test]
fn term_acts_only_after_confirm() {
    let mut s = Sleeper::start();
    let mut a = actions();
    let p = a
        .request(ActionKind::Signal(Sig::Term), &s.entry())
        .unwrap();
    assert!(p.describe().contains(&format!("pid {}", s.pid())) && p.describe().contains("sleep"));
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert!(s.alive(), "request alone must not signal");
    assert_eq!(a.confirm(p.token), ActionOutcome::Done);
    assert_eq!(s.0.wait().unwrap().signal(), Some(15));
}

#[test]
fn renice_raises_nice_after_confirm() {
    let s = Sleeper::start();
    let mut a = actions();
    let e = s.entry();
    let p = a.request(ActionKind::Renice(e.nice + 5), &e).unwrap();
    assert_eq!(identity(Path::new("/proc"), s.pid()).unwrap().1, e.nice);
    assert_eq!(a.confirm(p.token), ActionOutcome::Done);
    assert_eq!(identity(Path::new("/proc"), s.pid()).unwrap().1, e.nice + 5);
}

#[test]
fn changed_identity_sends_nothing() {
    // TC-023: the pid now belongs to "another" process.
    let mut s = Sleeper::start();
    let mut a = actions();
    let mut e = s.entry();
    e.start_ticks += 1;
    let p = a.request(ActionKind::Signal(Sig::Kill), &e).unwrap();
    assert_eq!(
        a.confirm(p.token),
        ActionOutcome::Refused(Reason::IdentityChanged)
    );
    assert!(s.alive());
}

#[test]
fn exited_process_is_gone() {
    let mut s = Sleeper::start();
    let mut a = actions();
    let e = s.entry();
    let p = a.request(ActionKind::Signal(Sig::Term), &e).unwrap();
    s.0.kill().unwrap();
    s.0.wait().unwrap();
    assert_eq!(a.confirm(p.token), ActionOutcome::Refused(Reason::Gone));
}
