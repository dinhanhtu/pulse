use std::time::Duration;

use super::tests_rig::Rig;

#[test]
fn the_subtitle_says_how_often_the_list_updates() {
    // CT-001 1.4: the rows move every 2 s, the panel says so.
    let mut r = Rig::new(true);
    r.view.set_scan_period(Duration::from_secs(2));
    r.frame(vec![]);
    let sub = r
        .texts
        .iter()
        .find(|t| t.contains(" units"))
        .expect("subtitle");
    assert!(sub.ends_with("units · every 2 s"), "{sub}");
}

#[test]
fn without_a_known_period_the_subtitle_stays_the_unit_count() {
    let r = Rig::new(true);
    let sub = r
        .texts
        .iter()
        .find(|t| t.contains(" units"))
        .expect("subtitle");
    assert!(!sub.contains("every"), "{sub}");
}
