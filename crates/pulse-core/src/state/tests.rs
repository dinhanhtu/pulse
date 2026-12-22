use super::*;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pulse-state-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn round_trip_keeps_layout_and_drops_the_filter() {
    // TC-011 / TC-034 steps 1-4.
    let dir = tmp("rt");
    let store = StateStore::new(Some(dir.join("pulse/ui.toml")));
    let mut s = FoldState::default();
    s.toggle_theme();
    s.toggle_card(CardId::Cpu);
    s.toggle_card(CardId::Network);
    s.toggle_unit(&UnitPath::parse("/system.slice/docker.service"));
    s.set_sort(SortKey::Name);
    s.proc_mode = ProcMode::Flat;
    s.set_filter("secret");
    store.save(&s).unwrap();
    let text = fs::read_to_string(dir.join("pulse/ui.toml")).unwrap();
    assert!(
        !text.contains("secret") && text.contains("/system.slice/docker.service"),
        "{text}"
    );
    let got = store.load();
    assert!(got.notice.is_none());
    assert_eq!(
        got.fold,
        FoldState {
            filter: String::new(),
            ..s
        }
    );
    assert_eq!(
        fs::read_dir(dir.join("pulse")).unwrap().count(),
        1,
        "no temp file left behind"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_state_reads_and_writes_nothing() {
    let dir = tmp("ns");
    let store = StateStore::new(None);
    store.save(&FoldState::default()).unwrap();
    assert!(store.load().notice.is_none());
    assert!(!dir.exists());
}

#[test]
fn corrupt_or_foreign_version_is_ignored_and_left_untouched() {
    // TC-034 step 6: defaults, one notice, file bytes unchanged.
    let dir = tmp("bad");
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("ui.toml");
    for bad in [
        "theme = [[[",
        "version = 9\ntheme = \"light\"\n",
        "version = 1\nsort = \"bogus\"\n",
    ] {
        fs::write(&p, bad).unwrap();
        let got = StateStore::new(Some(p.clone())).load();
        assert_eq!(got.fold, FoldState::default());
        assert!(got.notice.is_some(), "{bad}");
        assert_eq!(fs::read_to_string(&p).unwrap(), bad);
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn missing_file_is_silent_and_path_follows_xdg() {
    assert!(
        StateStore::new(Some(tmp("none").join("ui.toml")))
            .load()
            .notice
            .is_none()
    );
    assert_eq!(
        default_path(Some("/x"), Some("/h")),
        Some("/x/pulse/ui.toml".into())
    );
    assert_eq!(
        default_path(None, Some("/h")),
        Some("/h/.local/state/pulse/ui.toml".into())
    );
    assert_eq!(default_path(Some(""), None), None);
}

#[test]
fn an_open_why_card_survives_a_restart_as_the_word_why() {
    // TC-025: the card is remembered like any other, and the file spells it `why`.
    let dir = tmp("why");
    let store = StateStore::new(Some(dir.join("ui.toml")));
    let mut s = FoldState::default();
    s.toggle_card(CardId::Why);
    store.save(&s).unwrap();
    assert!(
        fs::read_to_string(dir.join("ui.toml"))
            .unwrap()
            .contains("\"why\"")
    );
    assert!(store.load().fold.is_expanded(CardId::Why));
    fs::remove_dir_all(&dir).unwrap();
}
