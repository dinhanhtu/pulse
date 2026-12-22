use std::fs;
use std::time::Duration;

use pulse_core::fold::ThemeChoice;

use super::*;

fn opts() -> Options {
    Options {
        theme: None,
        interval: Duration::from_secs(1),
        read_only: false,
        no_state: false,
        reduce_motion: false,
        debug: false,
    }
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pulse-session-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn no_state_touches_no_file() {
    let dir = scratch("nostate");
    let mut o = opts();
    o.no_state = true;
    let s = store(&o, Some(dir.to_str().unwrap()), None);
    let (mut fold, notice) = initial_fold(&s, &o);
    assert!(notice.is_none());
    fold.toggle_theme();
    s.save(&fold).unwrap();
    assert!(!dir.exists(), "--no-state must not create {dir:?}");
}

#[test]
fn saved_theme_is_restored_and_the_flag_overrides_it() {
    let dir = scratch("theme");
    let o = opts();
    let s = store(&o, Some(dir.to_str().unwrap()), None);
    let fold = FoldState {
        theme: ThemeChoice::Light,
        ..FoldState::default()
    };
    s.save(&fold).unwrap();
    assert_eq!(initial_fold(&s, &o).0.theme, ThemeChoice::Light);
    let mut forced = opts();
    forced.theme = Some(ThemeChoice::Dark);
    forced.reduce_motion = true;
    let (fold, _) = initial_fold(&s, &forced);
    assert_eq!(fold.theme, ThemeChoice::Dark);
    assert!(fold.reduce_motion);
    let _ = fs::remove_dir_all(&dir);
}
