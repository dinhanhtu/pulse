use std::sync::atomic::Ordering;

use super::*;
use crate::fake::Fake;

const FAST: Timing = Timing {
    deadline: Duration::from_millis(150),
    poll: Duration::from_millis(2),
    rss_every: Duration::from_millis(4),
};

#[test]
fn a_child_that_exits_is_reported_with_its_status() {
    let mut f = Fake::new(3, ExitKind::Code(0), Some(10));
    assert_eq!(
        watch(&mut f, &FAST, 100).unwrap(),
        Verdict::Exited(ExitKind::Code(0))
    );
    assert!(!f.killed.load(Ordering::SeqCst));
}

#[test]
fn a_child_that_outlives_the_deadline_is_killed() {
    let mut f = Fake::new(u32::MAX, ExitKind::Code(0), Some(10));
    assert_eq!(watch(&mut f, &FAST, 100).unwrap(), Verdict::TimedOut);
    assert!(f.killed.load(Ordering::SeqCst));
}

#[test]
fn a_child_over_the_memory_cap_is_killed_at_once() {
    let mut f = Fake::new(u32::MAX, ExitKind::Code(0), Some(101));
    let start = Instant::now();
    assert_eq!(
        watch(&mut f, &FAST, 100).unwrap(),
        Verdict::MemoryBreach { rss_mib: 101 }
    );
    assert!(f.killed.load(Ordering::SeqCst));
    assert!(
        start.elapsed() < FAST.deadline,
        "killed on the breach, not at the deadline"
    );
}

#[test]
fn exactly_the_cap_is_allowed_and_unreadable_memory_is_not_a_breach() {
    let mut at = Fake::new(5, ExitKind::Code(0), Some(100));
    assert!(matches!(
        watch(&mut at, &FAST, 100).unwrap(),
        Verdict::Exited(_)
    ));
    let mut unknown = Fake::new(5, ExitKind::Code(0), None);
    assert!(matches!(
        watch(&mut unknown, &FAST, 100).unwrap(),
        Verdict::Exited(_)
    ));
}

#[test]
fn a_signal_exit_is_kept_apart_from_a_code() {
    let mut f = Fake::new(0, ExitKind::Signal(9), None);
    assert_eq!(
        watch(&mut f, &FAST, 100).unwrap(),
        Verdict::Exited(ExitKind::Signal(9))
    );
}
