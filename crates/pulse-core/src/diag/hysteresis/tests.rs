use super::*;
use crate::diag::testkit::unit;
use Severity::{Critical, Info, Warning};

/// Feed a level per sample; returns the severity shown after each.
fn run(levels: &[Option<Severity>], below: &[bool]) -> Vec<Option<Severity>> {
    let mut t = Track::default();
    levels
        .iter()
        .zip(below)
        .enumerate()
        .map(|(i, (l, b))| t.step(*l, *b, i as u32).map(|a| a.severity))
        .collect()
}

fn over(n: usize, l: Severity) -> Vec<Option<Severity>> {
    vec![Some(l); n]
}

#[test]
fn raised_only_after_two_consecutive_samples_over() {
    let shown = run(
        &[Some(Warning), None, Some(Warning), Some(Warning)],
        &[false, true, false, false],
    );
    assert_eq!(shown, [None, None, None, Some(Warning)]);
}

#[test]
fn cleared_only_after_four_samples_under_the_clear_line() {
    let mut levels = over(2, Warning);
    levels.extend([None; 4]);
    let shown = run(&levels, &[false, false, true, true, true, true]);
    assert_eq!(
        shown[4],
        Some(Warning),
        "three under the line is not enough"
    );
    assert_eq!(shown[5], None);
}

#[test]
fn a_value_between_the_lines_holds_the_finding_and_breaks_the_clear_streak() {
    let mut levels = over(2, Warning);
    levels.extend([None; 8]);
    // three under the line, one between, then four under the line
    let below = [
        false, false, true, true, true, false, true, true, true, true,
    ];
    let shown = run(&levels, &below);
    assert_eq!(
        shown[8],
        Some(Warning),
        "three after the break are not enough"
    );
    assert_eq!(shown[9], None);
}

#[test]
fn severity_goes_up_after_two_and_down_after_four() {
    let mut levels = over(2, Warning);
    levels.extend(over(2, Critical));
    levels.extend(over(3, Warning));
    levels.extend(over(1, Warning));
    let shown = run(&levels, &[false; 8]);
    assert_eq!(
        shown[2],
        Some(Warning),
        "one critical sample does not raise the severity"
    );
    assert_eq!(shown[3], Some(Critical));
    assert_eq!(
        shown[6],
        Some(Critical),
        "three lower samples do not lower it"
    );
    assert_eq!(shown[7], Some(Warning));
}

#[test]
fn a_raise_starts_at_the_weakest_level_of_its_streak() {
    let shown = run(&[Some(Critical), Some(Warning)], &[false; 2]);
    assert_eq!(shown[1], Some(Warning));
}

#[test]
fn sixty_alternating_samples_never_raise_anything() {
    let levels: Vec<_> = (0..60).map(|i| (i % 2 == 0).then_some(Warning)).collect();
    let below: Vec<_> = (0..60).map(|i| i % 2 == 1).collect();
    assert!(run(&levels, &below).iter().all(Option::is_none));
}

#[test]
fn two_over_two_under_for_sixty_samples_changes_visibly_once() {
    let levels: Vec<_> = (0..60).map(|i| (i % 4 < 2).then_some(Info)).collect();
    let below: Vec<_> = (0..60).map(|i| i % 4 >= 2).collect();
    let shown = run(&levels, &below);
    let changes = shown.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(changes <= 2, "{changes} changes");
}

#[test]
fn the_unit_changes_only_after_three_agreeing_samples() {
    let mut a = Adopt::default();
    a.seed(Some((unit("/a/one"), Some("p".into()))));
    let other = || Some((unit("/a/two"), Some("q".into())));
    a.step(other());
    a.step(other());
    assert_eq!(
        a.current().map(|c| &c.0),
        Some(&unit("/a/one")),
        "two samples are not enough"
    );
    a.step(Some((unit("/a/one"), None)));
    a.step(other());
    a.step(other());
    assert_eq!(
        a.current().map(|c| &c.0),
        Some(&unit("/a/one")),
        "a sample for the old unit restarts the count"
    );
    a.step(other());
    assert_eq!(a.current(), other().as_ref());
}

#[test]
fn a_name_that_appears_needs_the_same_three_samples() {
    let mut a = Adopt::default();
    a.seed(None);
    for _ in 0..2 {
        a.step(Some((unit("/a/one"), None)));
    }
    assert!(a.current().is_none());
    a.step(Some((unit("/a/one"), None)));
    assert!(a.current().is_some());
}
