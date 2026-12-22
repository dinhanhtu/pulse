//! FE-012 / TC-034 / DATA-003: what the window saves, when, and the unfolded-tree marker.

use super::*;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pulse-seed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

// A tree the user fully unfolded saves as an empty `folded_units`, which a fresh file also has.
#[test]
fn a_fully_unfolded_tree_is_not_reseeded_after_a_restart() {
    let d = dir("unfolded");
    let store = StateStore::new(Some(d.join("ui.toml")));
    let seeded = FoldState {
        units_seeded: true,
        ..FoldState::default()
    };
    store.save(&seeded).unwrap();
    let got = store.load();
    assert!(got.fold.folded_units.is_empty());
    assert!(got.fold.units_seeded, "the marker must survive the file");
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_file_without_the_marker_has_never_been_seeded() {
    let d = dir("old");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("ui.toml"), "version = 1\ntheme = \"light\"\n").unwrap();
    let got = StateStore::new(Some(d.join("ui.toml"))).load();
    assert!(got.notice.is_none() && !got.fold.units_seeded);
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn nothing_is_written_until_the_user_changes_a_setting() {
    // TC-034 step 6: the corrupt file stays until a real change replaces it.
    let d = dir("sync");
    fs::create_dir_all(&d).unwrap();
    let p = d.join("ui.toml");
    fs::write(&p, "theme = [[[").unwrap();
    let mut store = StateStore::new(Some(p.clone()));
    let mut fold = store.load().fold;
    store.baseline(&fold);
    assert!(!store.sync(&fold).unwrap(), "nothing changed");
    fold.units_seeded = true;
    assert!(
        !store.sync(&fold).unwrap(),
        "the seeding is not a user change"
    );
    assert_eq!(fs::read_to_string(&p).unwrap(), "theme = [[[");
    fold.toggle_theme();
    assert!(store.sync(&fold).unwrap());
    assert!(
        !store.sync(&fold).unwrap(),
        "same state is not written twice"
    );
    let back = store.load();
    assert!(back.notice.is_none());
    assert_eq!(
        (back.fold.theme, back.fold.units_seeded),
        (fold.theme, true)
    );
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_flag_override_at_start_is_not_saved_by_itself() {
    let d = dir("flag");
    let mut store = StateStore::new(Some(d.join("ui.toml")));
    let mut fold = FoldState::default();
    fold.toggle_theme(); // as `--theme light` does before the window opens
    store.baseline(&fold);
    assert!(!store.sync(&fold).unwrap());
    assert!(!d.exists());
}

#[test]
fn without_a_path_sync_writes_nothing() {
    let mut store = StateStore::new(None);
    let mut fold = FoldState::default();
    store.baseline(&fold);
    fold.toggle_card(CardId::Cpu);
    assert!(!store.sync(&fold).unwrap());
}
