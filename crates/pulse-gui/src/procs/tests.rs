//! UI-007 / UI-008 / TC-017 / TC-019: what the panel lists, folded, searched and sorted.

use pulse_core::fold::{ProcMode, SortKey};
use pulse_core::procs::tree::{Totals, build};
use pulse_core::procs::{ProcessEntry, UnitPath};
use pulse_scene::procrows::RowKind;

use super::*;

fn p(pid: u32, unit: &str, name: &str, cpu: f32, rss: u64) -> ProcessEntry {
    ProcessEntry {
        pid,
        start_ticks: 1,
        name: name.into(),
        cmdline: name.into(),
        uid: 1000,
        state: 'S',
        cpu_pct: cpu,
        rss,
        nice: 0,
        unit: UnitPath::parse(unit),
    }
}

/// `units` slices of `per` processes each. Folded, a slice is one row; searched, every process is.
pub(super) fn table_of(units: u32, per: u32) -> ProcTable {
    let entries: Vec<_> = (1..=units)
        .flat_map(|u| (0..per).map(move |j| (u, u * 1000 + j)))
        .map(|(u, pid)| p(pid, &format!("/u{u}.slice"), "w", 1.0, 10))
        .collect();
    let tree = build(&entries, &Totals::new());
    ProcTable {
        entries,
        tree,
        cgroup_v2: true,
    }
}

pub(super) fn table() -> ProcTable {
    let entries = vec![
        p(1, "/system.slice/sshd.service", "sshd", 1.0, 10),
        p(2, "/system.slice/nginx.service", "nginx", 20.0, 50),
        p(3, "/system.slice/nginx.service", "nginx-worker", 30.0, 60),
        p(4, "/user.slice/app.scope", "firefox", 5.0, 900),
    ];
    let tree = build(&entries, &Totals::new());
    ProcTable {
        entries,
        tree,
        cgroup_v2: true,
    }
}

fn labels(panel: &ProcPanel) -> Vec<&str> {
    panel.rows.iter().map(|r| r.label.as_str()).collect()
}

fn fresh() -> (ProcPanel, FoldState) {
    let mut panel = ProcPanel::default();
    let mut fold = FoldState::default();
    panel.sync(Some(&table()), &mut fold, true);
    (panel, fold)
}

// UI-007: the first view is the top-level slices, one summed row each, busiest first.
#[test]
fn the_first_view_is_collapsed_top_level_slices_sorted_by_cpu() {
    let (panel, fold) = fresh();
    assert_eq!(labels(&panel), ["system.slice", "user.slice"]);
    let sys = &panel.rows[0];
    assert_eq!((sys.kind, sys.open), (RowKind::Group, Some(false)));
    assert_eq!((sys.count, sys.mem), (3, 120));
    assert_eq!(sys.cpu, 51.0);
    assert_eq!(panel.rows[1].count, 1);
    assert!(fold.folded_units.contains(&UnitPath::parse("/user.slice")));
}

#[test]
fn an_unfolded_group_stays_unfolded_across_samples() {
    let (mut panel, mut fold) = fresh();
    fold.toggle_unit(&UnitPath::parse("/system.slice"));
    panel.mark_dirty();
    panel.sync(Some(&table()), &mut fold, false);
    assert_eq!(
        labels(&panel)[..3],
        ["system.slice", "nginx.service", "nginx-worker"]
    );
    panel.sync(Some(&table()), &mut fold, true);
    assert_eq!(
        labels(&panel)[1],
        "nginx.service",
        "the next sample keeps it"
    );
}

// The slices are folded once; reopening the panel must not fold them again.
#[test]
fn only_the_first_table_seeds_the_folds() {
    let (mut panel, mut fold) = fresh();
    fold.folded_units.clear();
    panel.sync(Some(&table()), &mut fold, true);
    assert!(fold.folded_units.is_empty());
    assert_eq!(panel.rows.len(), 9);
}

// UI-008: a search opens the groups that hold a match and leaves the remembered folds alone.
#[test]
fn a_search_opens_matching_groups_only_while_it_lasts() {
    let (mut panel, mut fold) = fresh();
    let remembered = fold.folded_units.clone();
    fold.filter = "firefox".into();
    panel.mark_dirty();
    panel.sync(Some(&table()), &mut fold, false);
    assert_eq!(labels(&panel), ["user.slice", "app.scope", "firefox"]);
    assert_eq!(panel.rows[0].open, Some(true));
    fold.filter.clear();
    panel.mark_dirty();
    panel.sync(Some(&table()), &mut fold, false);
    assert_eq!(labels(&panel), ["system.slice", "user.slice"]);
    assert_eq!(fold.folded_units, remembered);
}

// TC-019 steps 1 and 2: flat mode sorted by memory, then a search inside it.
#[test]
fn flat_mode_sorts_by_memory_and_filters() {
    let (mut panel, mut fold) = fresh();
    fold.proc_mode = ProcMode::Flat;
    fold.set_sort(SortKey::Mem);
    panel.mark_dirty();
    panel.sync(Some(&table()), &mut fold, false);
    assert_eq!(labels(&panel), ["firefox", "nginx-worker", "nginx", "sshd"]);
    assert!(panel.rows.iter().all(|r| r.kind == RowKind::Process));
    fold.set_sort(SortKey::Mem);
    panel.mark_dirty();
    panel.sync(Some(&table()), &mut fold, false);
    assert_eq!(labels(&panel)[0], "sshd", "the same key again reverses");
    fold.filter = "ngin".into();
    panel.mark_dirty();
    panel.sync(Some(&table()), &mut fold, false);
    assert_eq!(labels(&panel), ["nginx", "nginx-worker"]);
}

#[test]
fn a_closed_panel_has_no_table_and_leaves_the_folds_alone() {
    let mut panel = ProcPanel::default();
    let mut fold = FoldState::default();
    panel.sync(None, &mut fold, true);
    assert!(panel.rows.is_empty() && fold.folded_units.is_empty());
    assert_eq!(panel.header_model().value, "By unit");
    panel.sync(Some(&table()), &mut fold, true);
    let m = panel.header_model();
    assert_eq!(
        (m.value.as_str(), m.subtitle.as_str()),
        ("4 processes", "5 units")
    );
}
