//! FE-023 / TC-034: the terminal front end remembers the theme and the expanded cards the way the
//! window does, `--no-state` neither reads nor writes, and a corrupt file is left alone. The test
//! is the terminal: it presses the keys, reads what is drawn and then reads `ui.toml`.
#![cfg(feature = "tui")]

#[path = "../../pulse-tui/tests/common/mod.rs"]
mod common;

#[allow(
    dead_code,
    reason = "each test file uses its own part of the shared rig"
)]
mod pty_rig;

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use common::Pty;
use pty_rig::*;
use pulse_core::fold::ThemeChoice;
use pulse_scene::{Token, palette};

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("pulse-tui-state-{}-{name}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    fn file(&self) -> PathBuf {
        self.0.join("pulse/ui.toml")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Runs `pulse <flags> tui` to its first charts, presses `keys`, quits, and returns what was drawn.
fn session(dir: &Dir, flags: &[&str], keys: &[&[u8]]) -> String {
    let pty = Pty::open().unwrap();
    size(&pty, 100, 30, 8, 20);
    let mut args = flags.to_vec();
    args.extend(["tui", "--graphics", "kitty"]);
    let home = dir.0.to_str().unwrap();
    let mut child = spawn(&pty, &args, &[("XDG_STATE_HOME", home)]);
    let mut out = Vec::new();
    assert!(pty.read_until(&mut out, b"Memory", WAIT), "cards drawn");
    assert!(pty.read_until(&mut out, b"a=T,", WAIT), "a chart drawn");
    for k in keys {
        pty.write(k);
        pty.read_until(&mut out, b"never-appears", Duration::from_millis(400));
    }
    pty.write(b"q");
    assert_eq!(exit_code(&pty, &mut child, &mut out), Some(0));
    String::from_utf8_lossy(&out).into_owned()
}

fn card_bg(t: ThemeChoice) -> String {
    let c = palette(t).get(Token::Card);
    format!("48;2;{};{};{}", c.0, c.1, c.2)
}

const TOGGLE_THEME_AND_EXPAND_TWO: [&[u8]; 5] = [b"t", b"\t", b"\r", b"\t", b"\r"];

#[test]
fn theme_and_expanded_cards_are_saved_on_quit_and_back_at_the_next_start() {
    let d = Dir::new("roundtrip");
    session(&d, &[], &TOGGLE_THEME_AND_EXPAND_TWO);
    let saved = fs::read_to_string(d.file()).expect("ui.toml written");
    assert!(saved.contains("theme = \"light\""), "{saved}");
    assert!(
        saved.contains("cpu") && saved.contains("memory"),
        "two cards: {saved}"
    );
    let again = session(&d, &[], &[]);
    assert!(
        again.contains(&card_bg(ThemeChoice::Light)),
        "light colours"
    );
    assert!(again.contains("CPU ▾"), "the saved card is open again");
    assert_eq!(fs::read_to_string(d.file()).unwrap(), saved, "quiet start");
}

#[test]
fn no_state_neither_reads_nor_writes() {
    let d = Dir::new("nostate");
    let _ = session(&d, &[], &TOGGLE_THEME_AND_EXPAND_TWO);
    let saved = fs::read_to_string(d.file()).unwrap();
    let bare = session(&d, &["--no-state"], &TOGGLE_THEME_AND_EXPAND_TWO[1..2]);
    assert!(!bare.contains(&card_bg(ThemeChoice::Light)), "file ignored");
    assert_eq!(
        fs::read_to_string(d.file()).unwrap(),
        saved,
        "file unwritten"
    );
    let fresh = Dir::new("nostate-empty");
    session(&fresh, &["--no-state"], &TOGGLE_THEME_AND_EXPAND_TWO);
    assert!(!fresh.file().exists(), "nothing created");
}

#[test]
fn a_corrupt_file_is_ignored_and_untouched_until_the_user_changes_something() {
    let d = Dir::new("corrupt");
    fs::create_dir_all(d.0.join("pulse")).unwrap();
    fs::write(d.file(), "theme = [not toml").unwrap();
    let out = session(&d, &[], &[]);
    assert!(out.contains(&card_bg(ThemeChoice::Dark)), "defaults used");
    assert_eq!(fs::read_to_string(d.file()).unwrap(), "theme = [not toml");
    session(&d, &[], &[b"t"]);
    let text = fs::read_to_string(d.file()).unwrap();
    assert!(
        text.contains("theme = \"light\""),
        "replaced by the change: {text}"
    );
}

#[test]
fn a_theme_flag_alone_is_not_saved() {
    let d = Dir::new("flag");
    let out = session(&d, &["--theme", "light"], &[]);
    assert!(out.contains(&card_bg(ThemeChoice::Light)));
    assert!(!d.file().exists(), "an override is not a change");
}
