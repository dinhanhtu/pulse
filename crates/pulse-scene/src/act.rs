//! What both front ends say about process actions: the subject of a request, the words for each
//! refusal and the renice step. The rules themselves are the core's (`pulse_core::actions`).

use pulse_core::actions::{ActionKind, Reason};
use pulse_core::procs::{ProcessEntry, UnitPath};

mod gate;
pub use gate::Gate;

/// What the renice entry and the `r` key add to the current nice value.
const NICER: i32 = 5;

/// The part of a process the action rules look at. A row carries pid, name and nice; the rest
/// comes from the last scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub pid: u32,
    pub start_ticks: u64,
    pub uid: u32,
    pub nice: i32,
    pub name: String,
}

/// Five steps nicer, never past 19.
pub fn nicer(nice: i32) -> ActionKind {
    ActionKind::Renice((nice + NICER).min(19))
}

/// What the confirm button says: the action, not "OK".
pub fn verb(kind: ActionKind) -> &'static str {
    use pulse_core::actions::Sig;
    match kind {
        ActionKind::Signal(Sig::Term) => "Terminate",
        ActionKind::Signal(Sig::Kill) => "Kill",
        ActionKind::Signal(Sig::Stop) => "Stop",
        ActionKind::Signal(Sig::Cont) => "Continue",
        ActionKind::Renice(_) => "Renice",
    }
}

pub fn reason_text(r: Reason) -> &'static str {
    match r {
        Reason::NotOwner => "the process belongs to another user",
        Reason::IsInit => "pid 1 is the init process",
        Reason::IsSelf => "that is pulse itself",
        Reason::IdentityChanged => "the pid now belongs to a different process",
        Reason::WouldRaisePriority => "nice can only be raised, never lowered",
        Reason::ReadOnly => "pulse was started with --read-only",
        Reason::Gone => "the process has already exited",
        Reason::Busy => "another action is waiting for confirmation",
        Reason::Expired => "the confirmation expired",
    }
}

impl Subject {
    /// The core only reads these fields of a target; the rest of a scan row does not matter here.
    pub fn entry(&self) -> ProcessEntry {
        ProcessEntry {
            pid: self.pid,
            start_ticks: self.start_ticks,
            name: self.name.clone(),
            cmdline: String::new(),
            uid: self.uid,
            state: 'S',
            cpu_pct: 0.0,
            rss: 0,
            nice: self.nice,
            unit: UnitPath::root(),
        }
    }
}

#[cfg(test)]
mod tests_gate;

#[cfg(test)]
mod tests {
    use super::*;
    use pulse_core::actions::Sig;

    #[test]
    fn nicer_adds_five_and_stops_at_19() {
        assert_eq!(nicer(0), ActionKind::Renice(5));
        assert_eq!(nicer(17), ActionKind::Renice(19));
        assert_eq!(nicer(19), ActionKind::Renice(19));
        assert_ne!(nicer(0), ActionKind::Signal(Sig::Term));
    }

    #[test]
    fn each_action_has_its_own_verb() {
        assert_eq!(verb(ActionKind::Signal(Sig::Term)), "Terminate");
        assert_eq!(verb(ActionKind::Signal(Sig::Cont)), "Continue");
        assert_eq!(verb(nicer(0)), "Renice");
    }

    #[test]
    fn every_refusal_has_its_own_words() {
        use Reason::*;
        let all = [
            NotOwner,
            IsInit,
            IsSelf,
            IdentityChanged,
            WouldRaisePriority,
            ReadOnly,
            Gone,
            Busy,
            Expired,
        ];
        let mut texts: Vec<&str> = all.into_iter().map(reason_text).collect();
        texts.sort_unstable();
        texts.dedup();
        assert_eq!(texts.len(), all.len());
    }

    #[test]
    fn a_subject_becomes_the_entry_the_core_checks() {
        let s = Subject {
            pid: 42,
            start_ticks: 7,
            uid: 1000,
            nice: 3,
            name: "x".into(),
        };
        let e = s.entry();
        assert_eq!((e.pid, e.start_ticks, e.uid, e.nice), (42, 7, 1000, 3));
    }
}
