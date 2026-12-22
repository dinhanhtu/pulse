use pulse_core::fold::{FoldState, SortKey};
use pulse_core::procs::tree::{Totals, build};
use pulse_core::procs::{ProcTable, ProcessEntry, UnitPath};
use pulse_scene::procrows::RowKind;

use super::*;

pub(super) fn p(pid: u32, unit: &str, name: &str, cpu: f32) -> ProcessEntry {
    ProcessEntry {
        pid,
        start_ticks: u64::from(pid) * 10,
        name: name.into(),
        cmdline: name.into(),
        uid: 1000,
        state: 'S',
        cpu_pct: cpu,
        rss: 1 << 20,
        nice: 0,
        unit: UnitPath::parse(unit),
    }
}

pub(super) fn table(cpu: [f32; 3]) -> ProcTable {
    let entries = vec![
        p(2, "/system.slice/nginx.service", "nginx", cpu[0]),
        p(3, "/system.slice/nginx.service", "worker", cpu[1]),
        p(4, "/user.slice/app.scope", "firefox", cpu[2]),
    ];
    let tree = build(&entries, &Totals::new());
    ProcTable {
        entries,
        tree,
        cgroup_v2: true,
    }
}

fn labels(p: &ProcPanel) -> Vec<&str> {
    p.rows().iter().map(|r| r.label.as_str()).collect()
}

/// Opens every group so the processes are listed.
fn opened(fold: &mut FoldState) -> ProcPanel {
    let mut panel = ProcPanel::default();
    panel.sync(Some(&table([1.0, 2.0, 3.0])), fold, true);
    fold.folded_units.clear();
    panel.mark_dirty();
    panel.sync(Some(&table([1.0, 2.0, 3.0])), fold, false);
    panel
}

#[test]
fn the_first_scan_lists_the_top_level_units_folded() {
    let (mut fold, mut panel) = (FoldState::default(), ProcPanel::default());
    assert!(!panel.is_loaded());
    panel.sync(Some(&table([1.0, 2.0, 3.0])), &mut fold, true);
    assert!(panel.is_loaded() && fold.units_seeded);
    let mut got = labels(&panel);
    got.sort_unstable();
    assert_eq!(got, ["system.slice", "user.slice"]);
}

#[test]
fn a_closed_panel_forgets_its_rows_so_the_next_opening_shows_no_stale_list() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    assert!(panel.rows().len() > 2);
    panel.sync(None, &mut fold, false);
    assert!(panel.rows().is_empty() && !panel.is_loaded());
}

#[test]
fn the_cursor_starts_nowhere_and_stops_at_the_ends() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    assert_eq!(panel.cursor_row(), None);
    assert!(panel.step(1));
    assert_eq!(
        panel.cursor_row().map(|r| r.label.as_str()),
        Some("system.slice")
    );
    assert!(
        !panel.step(-1),
        "above the first row the caller takes the focus"
    );
    for _ in 0..panel.rows().len() {
        panel.step(1);
    }
    let last = panel.rows().last().map(|r| r.label.clone());
    assert_eq!(panel.cursor_row().map(|r| r.label.clone()), last);
    assert!(!panel.step(1));
}

#[test]
fn the_cursor_follows_its_process_when_a_new_scan_reorders_the_rows() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    while panel.cursor_row().is_none_or(|r| r.label != "nginx") {
        panel.step(1);
    }
    let before = panel.cursor_index();
    panel.sync(Some(&table([80.0, 2.0, 3.0])), &mut fold, true);
    assert_eq!(panel.cursor_row().map(|r| r.label.as_str()), Some("nginx"));
    assert_ne!(panel.cursor_index(), before, "nginx now sorts above worker");
}

#[test]
fn a_cursor_whose_process_exited_stays_on_the_same_line() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    for _ in 0..4 {
        panel.step(1);
    }
    let at = panel.cursor_index();
    let mut gone = table([1.0, 2.0, 3.0]);
    gone.entries
        .retain(|e| e.pid != panel.cursor_row().and_then(|r| r.pid).unwrap_or(0));
    gone.tree = build(&gone.entries, &Totals::new());
    panel.sync(Some(&gone), &mut fold, true);
    assert!(panel.cursor_index() <= at && panel.cursor_row().is_some());
}

#[test]
fn only_a_process_row_gives_a_subject_with_the_identity_of_the_scan() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    panel.step(1);
    assert_eq!(panel.cursor_row().map(|r| r.kind), Some(RowKind::Group));
    assert_eq!(panel.subject(), None);
    while panel.cursor_row().is_none_or(|r| r.label != "firefox") {
        panel.step(1);
    }
    let s = panel.subject().expect("a process");
    assert_eq!((s.pid, s.start_ticks, s.uid, s.nice), (4, 40, 1000, 0));
}

#[test]
fn folding_the_group_under_the_cursor_hides_and_shows_its_members() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    panel.step(1);
    let open = panel.rows().len();
    assert_eq!(panel.fold_key(&mut fold, Command::Collapse), Folded::Group);
    panel.sync(Some(&table([1.0, 2.0, 3.0])), &mut fold, false);
    assert!(panel.rows().len() < open);
    assert_eq!(
        panel.fold_key(&mut fold, Command::Collapse),
        Folded::Card,
        "already folded"
    );
    assert_eq!(panel.fold_key(&mut fold, Command::Toggle), Folded::Group);
    panel.sync(Some(&table([1.0, 2.0, 3.0])), &mut fold, false);
    assert_eq!(panel.rows().len(), open);
}

#[test]
fn folding_on_a_process_row_changes_nothing() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    while panel.cursor_row().is_none_or(|r| r.label != "firefox") {
        panel.step(1);
    }
    assert_eq!(panel.fold_key(&mut fold, Command::Toggle), Folded::Held);
    assert!(fold.folded_units.is_empty());
}

#[test]
fn a_changed_sort_or_filter_rebuilds_the_rows_without_a_new_scan() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    fold.set_filter("fire");
    panel.mark_dirty();
    panel.sync(Some(&table([1.0, 2.0, 3.0])), &mut fold, false);
    assert_eq!(labels(&panel), ["user.slice", "app.scope", "firefox"]);
    fold.set_filter("");
    fold.set_sort(SortKey::Pid);
    panel.mark_dirty();
    panel.sync(Some(&table([1.0, 2.0, 3.0])), &mut fold, false);
    assert!(panel.rows().len() > 3);
}

#[test]
fn the_window_keeps_the_cursor_in_view_and_does_not_jump_while_it_is() {
    let mut fold = FoldState::default();
    let mut panel = opened(&mut fold);
    assert_eq!(panel.window(3), 0..3);
    for _ in 0..5 {
        panel.step(1);
    }
    let w = panel.window(3);
    assert!(w.contains(&panel.cursor_index()) && w.len() == 3);
    panel.step(-1);
    assert_eq!(panel.window(3), w, "still visible: no scroll");
}
