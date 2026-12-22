use super::*;
use crate::procs::tree::entry;

const ME: u32 = 1000;

fn actions() -> Actions {
    let mut a = Actions::new(false, 999_999, ME);
    a.users = UserNames::parse("alice:x:1000:100::/:/bin/sh\n");
    a
}

fn term() -> ActionKind {
    ActionKind::Signal(Sig::Term)
}

#[test]
fn every_forbidden_request_is_refused_with_its_reason() {
    // TC-022
    let mut a = actions();
    let mut other = entry(50, "/", 0.0, 0);
    other.uid = 0;
    let mut nice5 = entry(51, "/", 0.0, 0);
    nice5.nice = 5;
    let cases = [
        (term(), entry(1, "/", 0.0, 0), Reason::IsInit),
        (term(), entry(999_999, "/", 0.0, 0), Reason::IsSelf),
        (term(), other, Reason::NotOwner),
        (
            ActionKind::Renice(3),
            nice5.clone(),
            Reason::WouldRaisePriority,
        ),
        (ActionKind::Renice(5), nice5, Reason::WouldRaisePriority),
        (
            ActionKind::Renice(20),
            entry(52, "/", 0.0, 0),
            Reason::WouldRaisePriority,
        ),
    ];
    for (kind, target, want) in cases {
        assert_eq!(
            a.request(kind, &target).unwrap_err(),
            want,
            "{kind:?} on {}",
            target.pid
        );
    }
    let mut ro = Actions::new(true, 999_999, ME);
    assert_eq!(
        ro.request(term(), &entry(60, "/", 0.0, 0)).unwrap_err(),
        Reason::ReadOnly
    );
}

#[test]
fn describe_names_pid_command_owner_and_action() {
    let mut a = actions();
    let p = a.request(term(), &entry(4242, "/", 0.0, 0)).unwrap();
    assert_eq!(
        p.describe(),
        "send TERM to pid 4242 (p4242), owned by alice"
    );
    a.cancel(p.token);
    let r = a
        .request(ActionKind::Renice(5), &entry(4242, "/", 0.0, 0))
        .unwrap();
    assert_eq!(
        r.describe(),
        "set nice 5 on pid 4242 (p4242), owned by alice"
    );
}

#[test]
fn only_one_pending_at_a_time_and_it_expires() {
    // TC-023 (repeat) and the 60 s expiry.
    let mut a = actions();
    let t0 = Instant::now();
    let e = entry(70, "/", 0.0, 0);
    let first = a.request_at(term(), &e, t0).unwrap();
    assert_eq!(
        a.request_at(term(), &e, t0 + Duration::from_secs(1))
            .unwrap_err(),
        Reason::Busy
    );
    a.cancel(first.token);
    let second = a.request_at(term(), &e, t0).unwrap();
    assert_ne!(first.token, second.token);
    let late = t0 + EXPIRY + Duration::from_secs(1);
    assert_eq!(
        a.confirm_at(second.token, late),
        ActionOutcome::Refused(Reason::Expired)
    );
    assert!(
        a.request_at(term(), &e, late).is_ok(),
        "an expired pending no longer blocks"
    );
}

#[test]
fn unknown_and_spent_tokens_do_nothing() {
    let mut a = actions();
    assert_eq!(a.confirm(7), ActionOutcome::Refused(Reason::Expired));
    let mut gone = entry(2_000_000_000, "/", 0.0, 0);
    gone.start_ticks = 1;
    let p = a.request(term(), &gone).unwrap();
    assert_eq!(a.confirm(p.token), ActionOutcome::Refused(Reason::Gone));
    assert_eq!(
        a.confirm(p.token),
        ActionOutcome::Refused(Reason::Expired),
        "a confirmation is single use"
    );
}
