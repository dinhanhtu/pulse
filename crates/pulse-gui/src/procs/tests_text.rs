//! UI-007 / TC-017 polish: long names end in an ellipsis, the count column has a head, and the
//! PID and User heads say what they do in the grouped view.

use pulse_core::procs::UnitPath;
use pulse_core::procs::tree::{Totals, build};

use super::layout::{cols, head_hint};
use super::tests_rig::Rig;
use super::*;

const LONG: &str = "systemd-extremely-long-unit-name-that-cannot-fit-in-a-narrow-column.service";

fn long_table() -> ProcTable {
    let unit = format!("/{LONG}");
    let mut entries = super::tests::table().entries;
    entries[0].unit = UnitPath::parse(&unit);
    let tree = build(&entries, &Totals::new());
    ProcTable {
        entries,
        tree,
        cgroup_v2: true,
    }
}

#[test]
fn a_name_wider_than_its_column_ends_in_an_ellipsis_and_short_ones_do_not() {
    let mut r = Rig::new(true);
    r.table = long_table();
    r.load();
    let cut: Vec<_> = r.texts.iter().filter(|t| t.ends_with('…')).collect();
    assert!(
        cut.iter().any(|t| t.starts_with("systemd-extremely")),
        "the long unit is cut with an ellipsis: {:?}",
        r.texts
    );
    assert!(
        r.texts.iter().any(|t| t == "user.slice"),
        "a short name is whole"
    );
    assert!(
        !r.texts
            .iter()
            .any(|t| t.starts_with("systemd-extremely") && !t.ends_with('…'))
    );
}

#[test]
fn the_count_column_has_a_head() {
    let mut r = Rig::new(true);
    r.load();
    assert!(r.texts.iter().any(|t| t == "Procs"), "{:?}", r.texts);
    // It must sit left of the sortable heads, over the count numbers.
    assert!(cols(400.0).count.end <= cols(400.0).cpu.start);
}

#[test]
fn pid_and_user_heads_explain_that_units_keep_their_name_order_when_grouped() {
    use pulse_core::fold::{ProcMode::*, SortKey::*};
    assert!(
        head_hint(Pid, Grouped)
            .unwrap()
            .contains("inside each unit")
    );
    assert!(head_hint(User, Grouped).is_some());
    assert_eq!(head_hint(Pid, Flat), None);
    assert_eq!(head_hint(Cpu, Grouped), None);
    assert_eq!(head_hint(Name, Grouped), None);
}

// A unit on six cores really uses 593 % of one: the column says so instead of stopping at 100 %.
#[test]
fn the_cpu_column_shows_a_multi_core_share_unclamped() {
    let mut r = Rig::new(true);
    let mut entries = super::tests::table().entries;
    entries[3].cpu_pct = 593.4;
    r.table = ProcTable {
        tree: build(&entries, &Totals::new()),
        entries,
        cgroup_v2: true,
    };
    r.load();
    assert!(r.texts.iter().any(|t| t == "593%"), "{:?}", r.texts);
}
