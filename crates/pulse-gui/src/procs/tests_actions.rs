//! UI-009 / UI-010 / TC-021 / TC-022 through the real widgets: select a row, open the menu or
//! press a key, read the confirmation, answer it. Only the spawned `sleep` is ever confirmed;
//! the fixture pids are never signalled.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use eframe::egui::Key;
use pulse_core::procs::scan::identity;
use pulse_core::procs::tree::{Totals, build};

use super::tests_rig::Rig;
use crate::dialog::Dialog;

/// A key, plus the frame a new popup needs before it paints (egui sizes areas invisibly first).
fn press(r: &mut Rig, k: &str) {
    r.text(k);
    r.frame(vec![]);
}

fn flat() -> Rig {
    let mut r = Rig::new(true);
    r.flat();
    assert_eq!(r.rows(), ["nginx-worker", "nginx", "firefox", "sshd"]);
    r
}

#[test]
fn a_selected_row_and_x_open_a_confirmation_that_names_everything() {
    let mut r = flat();
    r.click(r.row_at("nginx-worker"));
    press(&mut r, "x");
    assert!(r.view.dialog.is_open());
    assert!(
        r.painted("send TERM to pid 3 (nginx-worker), owned by"),
        "{:?}",
        r.texts
    );
    assert!(r.painted("Cancel") && r.painted("Terminate"));
    r.key(Key::Escape);
    assert!(!r.view.dialog.is_open(), "Esc cancels and sends nothing");
    assert!(r.view.dialog.toast_text().is_none());
}

#[test]
fn the_keys_map_to_the_five_actions() {
    let mut r = flat();
    r.click(r.row_at("nginx"));
    let cases = [
        ("x", "send TERM"),
        ("X", "send KILL"),
        ("z", "send STOP"),
        ("Z", "send CONT"),
        ("r", "set nice 5 on pid 2"),
    ];
    for (key, want) in cases {
        press(&mut r, key);
        assert!(r.painted(want), "{key}: {:?}", r.texts);
        r.key(Key::Escape);
    }
}

#[test]
fn a_key_on_a_refused_row_shows_the_reason_instead() {
    let mut r = flat();
    r.click(r.row_at("sshd"));
    press(&mut r, "x");
    assert!(!r.view.dialog.is_open());
    assert!(r.painted("pid 1 is the init process"), "{:?}", r.texts);
}

#[test]
fn the_confirmation_takes_the_keys_from_everything_behind_it() {
    let mut r = flat();
    r.click(r.row_at("nginx"));
    press(&mut r, "x");
    // A click inside the dialog takes the focus off Cancel: only the dialog's own guard is left.
    r.click(r.at("Confirm"));
    press(&mut r, "q");
    assert!(!r.closed, "q does not quit while a confirmation waits");
    press(&mut r, "f");
    assert_eq!(r.view.fold.proc_mode, pulse_core::fold::ProcMode::Flat);
    assert!(r.view.dialog.is_open());
}

#[test]
fn the_row_menu_lists_five_entries_and_choosing_one_opens_the_confirmation() {
    let mut r = flat();
    r.right_click(r.row_at("nginx-worker"));
    for label in ["Terminate", "Kill", "Stop", "Continue", "Renice +5"] {
        assert!(r.painted(label), "{label}: {:?}", r.texts);
    }
    assert!(
        !r.painted("another user"),
        "an own process has no disabled entry"
    );
    r.click(r.at("Kill"));
    assert!(r.view.dialog.is_open());
    assert!(r.painted("send KILL to pid 3"), "{:?}", r.texts);
}

#[test]
fn another_users_process_has_disabled_entries_with_the_reason_shown() {
    // The user is uid 1001 here; every fixture process is uid 1000.
    let mut r = Rig::with_dialog(true, Dialog::with_identity(false, 999_999, 1001));
    r.flat();
    r.right_click(r.row_at("nginx"));
    assert!(r.painted("Terminate") && r.painted("the process belongs to another user"));
    r.click(r.at("Terminate"));
    assert!(!r.view.dialog.is_open(), "a disabled entry does nothing");
}

#[test]
fn pid_1_shows_its_own_reason() {
    let mut r = flat();
    r.right_click(r.row_at("sshd"));
    assert!(r.painted("pid 1 is the init process"), "{:?}", r.texts);
}

#[test]
fn read_only_leaves_no_entry_point() {
    let mut r = Rig::with_dialog(true, Dialog::with_identity(true, 999_999, 1000));
    r.flat();
    r.click(r.row_at("nginx"));
    for k in ["x", "X", "z", "Z", "r"] {
        press(&mut r, k);
    }
    assert!(!r.view.dialog.is_open() && r.view.dialog.toast_text().is_none());
    r.right_click(r.row_at("nginx"));
    assert!(
        !r.painted("Terminate") && !r.painted("Renice"),
        "{:?}",
        r.texts
    );
    assert!(!r.closed);
}

struct Sleeper(Child);

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Puts a real `sleep 600` in the table where firefox was.
fn with_sleeper(r: &mut Rig) -> Sleeper {
    let c = Command::new("sleep")
        .arg("600")
        .stdout(Stdio::null())
        .spawn()
        .expect("sleep");
    let (start, _) = identity(Path::new("/proc"), c.id()).expect("alive");
    let e = &mut r.table.entries[3];
    (e.pid, e.start_ticks, e.name) = (c.id(), start, "sleeper".into());
    r.table.tree = build(&r.table.entries, &Totals::new());
    r.flat();
    Sleeper(c)
}

#[test]
fn cancel_leaves_the_process_alone_and_confirm_ends_it_and_says_so() {
    let mut r = flat();
    let mut s = with_sleeper(&mut r);
    r.click(r.row_at("sleeper"));
    press(&mut r, "x");
    r.click(r.at("Cancel"));
    assert!(!r.view.dialog.is_open());
    assert!(s.0.try_wait().unwrap().is_none(), "Cancel sent nothing");
    press(&mut r, "x");
    assert!(
        s.0.try_wait().unwrap().is_none(),
        "nothing before Terminate is pressed"
    );
    r.click(r.at("Terminate"));
    let mut sig = None;
    for _ in 0..100 {
        if let Some(st) = s.0.try_wait().unwrap() {
            sig = st.signal();
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(sig, Some(15));
    assert!(
        r.painted(&format!("pid {}", s.0.id())) && r.painted("Done"),
        "{:?}",
        r.texts
    );
}
