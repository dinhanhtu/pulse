use pulse_core::procs::tree::{Totals, build};

use super::*;

pub(super) fn p(pid: u32, unit: &str, name: &str, cpu: f32, rss: u64) -> ProcessEntry {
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

pub(super) fn users() -> UserNames {
    UserNames::parse("alice:x:1000:100::/:/bin/sh\n")
}

fn labels(rows: &[ProcRow]) -> Vec<(u16, &str)> {
    rows.iter().map(|r| (r.depth, r.label.as_str())).collect()
}

#[test]
fn grouped_rows_follow_the_tree_sorted_by_cpu() {
    let rows = proc_rows(&table(), &FoldState::default(), &users());
    assert_eq!(
        labels(&rows),
        [
            (0, "system.slice"),
            (1, "nginx.service"),
            (2, "nginx-worker"),
            (2, "nginx"),
            (1, "sshd.service"),
            (2, "sshd"),
            (0, "user.slice"),
            (1, "app.scope"),
            (2, "firefox"),
        ]
    );
    assert_eq!(rows[0].open, Some(true));
    assert_eq!(rows[0].count, 3);
    assert_eq!(rows[2].user, "alice");
    assert_eq!(rows[2].pid, Some(3));
}

#[test]
fn a_folded_unit_keeps_its_row_and_drops_its_members() {
    let mut f = FoldState::default();
    f.toggle_unit(&UnitPath::parse("/system.slice/nginx.service"));
    let rows = proc_rows(&table(), &f, &users());
    let nginx = rows.iter().find(|r| r.label == "nginx.service").unwrap();
    assert_eq!(nginx.open, Some(false));
    assert!(!rows.iter().any(|r| r.label == "nginx-worker"));
    assert!(rows.iter().any(|r| r.label == "sshd"));
}

#[test]
fn a_filter_hides_groups_without_matches_and_opens_folded_ones_with_matches() {
    let mut f = FoldState::default();
    f.toggle_unit(&UnitPath::parse("/system.slice/nginx.service"));
    f.toggle_unit(&UnitPath::parse("/system.slice"));
    f.set_filter("worker");
    let rows = proc_rows(&table(), &f, &users());
    assert_eq!(
        labels(&rows),
        [
            (0, "system.slice"),
            (1, "nginx.service"),
            (2, "nginx-worker")
        ]
    );
    assert!(
        rows.iter()
            .filter(|r| r.kind == RowKind::Group)
            .all(|r| r.open == Some(true))
    );
    f.set_filter("");
    assert_eq!(
        proc_rows(&table(), &f, &users()).len(),
        4,
        "folds come back"
    );
}

#[test]
fn flat_view_sorts_and_searches_all_processes() {
    let mut f = FoldState {
        proc_mode: ProcMode::Flat,
        ..FoldState::default()
    };
    let pids = |f: &FoldState| {
        proc_rows(&table(), f, &users())
            .iter()
            .map(|r| r.pid.unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(pids(&f), [3, 2, 4, 1]);
    f.set_sort(SortKey::Mem);
    assert_eq!(pids(&f), [4, 3, 2, 1]);
    f.set_filter("NGINX");
    assert_eq!(pids(&f), [3, 2]);
    assert!(
        proc_rows(&table(), &f, &users())
            .iter()
            .all(|r| r.depth == 0 && r.open.is_none())
    );
}

#[test]
fn memory_sort_orders_units_by_their_total() {
    let mut f = FoldState::default();
    f.set_sort(SortKey::Mem);
    let rows = proc_rows(&table(), &f, &users());
    let tops: Vec<&str> = rows
        .iter()
        .filter(|r| r.depth == 0)
        .map(|r| r.label.as_str())
        .collect();
    assert_eq!(tops, ["user.slice", "system.slice"]);
}

// The GUI's PID head says units keep their name order while grouped; this is that promise.
#[test]
fn grouped_pid_sort_reorders_processes_inside_units_and_leaves_unit_order_alone() {
    let mut f = FoldState {
        sort: SortKey::Pid,
        sort_desc: false,
        ..FoldState::default()
    };
    let order = |f: &FoldState| -> Vec<String> {
        let rows = proc_rows(&table(), f, &users());
        rows.iter()
            .filter(|r| r.depth >= 1)
            .map(|r| r.label.clone())
            .collect()
    };
    let asc = order(&f);
    assert_eq!(
        asc,
        [
            "nginx.service",
            "nginx",
            "nginx-worker",
            "sshd.service",
            "sshd",
            "app.scope",
            "firefox"
        ]
    );
    f.sort_desc = true;
    let desc = order(&f);
    assert_eq!(
        desc,
        [
            "nginx.service",
            "nginx-worker",
            "nginx",
            "sshd.service",
            "sshd",
            "app.scope",
            "firefox"
        ]
    );
}
