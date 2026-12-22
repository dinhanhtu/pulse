use pulse_core::fold::CardId;
use pulse_core::procs::tree::{Totals, build};
use pulse_core::procs::{ProcTable, ProcessEntry, UnitPath};
use pulse_scene::keys::{Key, KeyMode};

use super::Ui;
use super::tests::press;
use crate::dialog::tests::Sleeper;

/// The child as a scanned process, next to a group of a stranger.
pub(super) fn table(child: &Sleeper) -> ProcTable {
    let s = child.subject();
    let mine = ProcessEntry {
        pid: s.pid,
        start_ticks: s.start_ticks,
        name: "sleep".into(),
        cmdline: "sleep 600".into(),
        uid: s.uid,
        state: 'S',
        cpu_pct: 1.0,
        rss: 1 << 20,
        nice: s.nice,
        unit: UnitPath::parse("/user.slice/app.scope"),
    };
    let entries = vec![mine];
    let tree = build(&entries, &Totals::new());
    ProcTable {
        entries,
        tree,
        cgroup_v2: true,
    }
}

/// Processes open and focused, the one group opened, the table scanned.
pub(super) fn open(read_only: bool, child: &Sleeper) -> Ui {
    let mut u = Ui::new(Default::default(), read_only);
    press(
        &mut u,
        &[Key::Tab, Key::Tab, Key::Tab, Key::Tab, Key::Enter],
    );
    assert!(u.in_panel());
    let t = table(child);
    u.procs.sync(Some(&t), &mut u.fold, true);
    u.fold.folded_units.clear();
    u.procs.mark_dirty();
    u.procs.sync(Some(&t), &mut u.fold, false);
    u
}

fn at(u: &Ui) -> String {
    u.procs
        .cursor_row()
        .map(|r| r.label.clone())
        .unwrap_or_default()
}

pub(super) fn down_to(u: &mut Ui, label: &str) {
    for _ in 0..=u.procs.rows().len() {
        if at(u) == label {
            return;
        }
        press(u, &[Key::Down]);
    }
    panic!(
        "no row {label}: {:?}",
        u.procs
            .rows()
            .iter()
            .map(|r| r.label.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn down_picks_rows_and_past_the_last_one_the_focus_wraps_to_the_first_card() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    press(&mut u, &[Key::Down]);
    assert_eq!(
        (at(&u).as_str(), u.focus),
        ("user.slice", Some(CardId::Processes))
    );
    for _ in 0..u.procs.rows().len() {
        press(&mut u, &[Key::Char('j')]);
    }
    assert_eq!(u.focus, Some(CardId::Cpu));
    assert!(!u.in_panel());
}

#[test]
fn up_from_the_first_row_returns_the_focus_to_the_card_above() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    press(&mut u, &[Key::Down, Key::Up]);
    assert_eq!(u.focus, Some(CardId::Disk));
}

#[test]
fn tab_leaves_the_panel_even_with_a_row_picked() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    press(&mut u, &[Key::Down, Key::Tab]);
    assert_eq!(u.focus, Some(CardId::Cpu));
}

#[test]
fn enter_and_the_arrows_fold_the_group_under_the_cursor_and_not_the_panel() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    press(&mut u, &[Key::Down]);
    let open_rows = u.procs.rows().len();
    press(&mut u, &[Key::Left]);
    assert!(u.panel_open() && u.fold.folded_units.len() == 1);
    u.procs.sync(Some(&table(&c)), &mut u.fold, false);
    assert!(u.procs.rows().len() < open_rows);
    press(&mut u, &[Key::Right]);
    assert!(u.fold.folded_units.is_empty());
    press(&mut u, &[Key::Enter]);
    assert_eq!(u.fold.folded_units.len(), 1, "Enter toggles the group");
}

#[test]
fn left_on_a_process_closes_the_panel_and_enter_on_one_does_not() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    down_to(&mut u, "sleep");
    press(&mut u, &[Key::Enter]);
    assert!(u.panel_open());
    press(&mut u, &[Key::Left]);
    assert!(!u.panel_open());
    assert_eq!(u.procs.rows().len(), 0, "a closed panel keeps no list");
}

#[test]
fn typing_in_the_search_narrows_the_rows_and_up_down_still_pick_them() {
    let c = Sleeper::new();
    let mut u = open(false, &c);
    press(
        &mut u,
        &[
            Key::Char('/'),
            Key::Char('s'),
            Key::Char('l'),
            Key::Char('e'),
        ],
    );
    u.procs.sync(Some(&table(&c)), &mut u.fold, false);
    assert!(u.procs.rows().iter().any(|r| r.label == "sleep"));
    press(&mut u, &[Key::Down]);
    assert_eq!(u.mode, KeyMode::Filter);
    assert!(u.procs.cursor_row().is_some());
    press(
        &mut u,
        &[
            Key::Backspace,
            Key::Backspace,
            Key::Backspace,
            Key::Char('z'),
        ],
    );
    u.procs.sync(Some(&table(&c)), &mut u.fold, false);
    assert!(u.procs.rows().is_empty(), "nothing matches z");
}
