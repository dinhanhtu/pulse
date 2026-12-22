//! The gate asks the core and shows what it answers; these use subjects that never name a live
//! process, so nothing is ever signalled.

use super::*;
use pulse_core::actions::Sig;

fn subject(pid: u32, uid: u32) -> Subject {
    Subject {
        pid,
        start_ticks: 1,
        uid,
        nice: 0,
        name: "fake".into(),
    }
}

fn term() -> ActionKind {
    ActionKind::Signal(Sig::Term)
}

#[test]
fn read_only_has_no_entry_point_and_refuses_everything() {
    let mut g = Gate::with_identity(true, 1, 1000);
    assert!(!g.enabled());
    assert_eq!(
        g.request(term(), &subject(500, 1000)),
        Err(Reason::ReadOnly)
    );
    assert!(!g.is_open());
}

#[test]
fn the_core_refusals_come_back_as_they_are() {
    let mut g = Gate::with_identity(false, 99, 1000);
    assert_eq!(g.request(term(), &subject(1, 1000)), Err(Reason::IsInit));
    assert_eq!(g.request(term(), &subject(99, 1000)), Err(Reason::IsSelf));
    assert_eq!(g.request(term(), &subject(500, 0)), Err(Reason::NotOwner));
    assert_eq!(g.probe(term(), &subject(1, 1000)), Some(Reason::IsInit));
}

#[test]
fn a_probe_leaves_nothing_open_and_a_second_request_is_busy() {
    let mut g = Gate::with_identity(false, 99, 1000);
    let s = subject(500, 1000);
    assert_eq!(g.probe(term(), &s), None);
    assert!(!g.is_open());
    // pid 500 may not exist; the request is only checked against the rules until confirmed.
    assert!(g.request(term(), &s).is_ok() && g.is_open());
    assert_eq!(g.request(term(), &s), Err(Reason::Busy));
    assert!(g.describe().is_some_and(|d| d.contains("500")));
    g.cancel();
    assert!(!g.is_open() && g.describe().is_none());
    assert_eq!(g.confirm(), None, "a cancelled confirmation is spent");
}
