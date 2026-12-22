use super::screen::{rebuild_needed, wipe};
use super::tests::Rec;
use crate::layout::{Layout, Want, plan};

#[test]
fn wiping_deletes_every_image_before_the_screen_is_cleared() {
    let mut sink = Rec::default();
    let mut out = Vec::new();
    wipe(&mut sink, &mut out).unwrap();
    assert_eq!(sink.wiped, 1, "the images of the old geometry are deleted");
    assert!(String::from_utf8_lossy(&out).contains("\x1b[2J"), "{out:?}");
}

#[test]
fn only_a_changed_picture_of_the_screen_is_rebuilt() {
    let a = plan(120, 40, &[8; 4], Want::default());
    let same = a.clone();
    assert!(!rebuild_needed(&a, &same, false, false));
    let narrower = plan(80, 40, &[8; 4], Want::default());
    assert!(rebuild_needed(&a, &narrower, false, false), "resized cells");
    assert!(rebuild_needed(&a, &same, true, false), "other colours");
    assert!(
        rebuild_needed(&a, &same, false, true),
        "the terminal said it resized"
    );
    assert!(rebuild_needed(&a, &Layout::default(), false, false));
}
