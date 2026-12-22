//! The unit tree: one node per cgroup path that holds a process, plus its ancestors (BL-004).

use std::collections::{BTreeSet, HashMap};

use super::{ProcessEntry, TotalsFrom, UnitNode, UnitPath};

/// Every path that needs a node: the units of the processes and all of their ancestors.
pub fn node_paths(entries: &[ProcessEntry]) -> BTreeSet<UnitPath> {
    let mut set = BTreeSet::from([UnitPath::root()]);
    for e in entries {
        for n in 1..=e.unit.0.len() {
            set.insert(UnitPath(e.unit.0[..n].to_vec()));
        }
    }
    set
}

/// Cgroup-reported `(cpu_pct, mem)` per path, present only when the kernel gave both.
pub type Totals = HashMap<UnitPath, (f32, u64)>;

struct Ctx<'a> {
    procs: HashMap<&'a UnitPath, Vec<&'a ProcessEntry>>,
    kids: HashMap<UnitPath, Vec<UnitPath>>,
    cgroup: &'a Totals,
}

/// Returns the node and the plain process sums of its subtree (used when the cgroup has none).
fn node(ctx: &Ctx, path: &UnitPath) -> (UnitNode, f32, u64) {
    let mut n = UnitNode::new(path.clone());
    let own = ctx.procs.get(path).map(Vec::as_slice).unwrap_or_default();
    n.pids = own.iter().map(|e| e.pid).collect();
    n.pids.sort_unstable();
    let mut cpu: f32 = own.iter().map(|e| e.cpu_pct).sum();
    let mut mem: u64 = own.iter().map(|e| e.rss).sum();
    n.nprocs = n.pids.len() as u32;
    for k in ctx.kids.get(path).map(Vec::as_slice).unwrap_or_default() {
        let (child, c, m) = node(ctx, k);
        n.nprocs += child.nprocs;
        cpu += c;
        mem += m;
        n.children.push(child);
    }
    match ctx.cgroup.get(path) {
        Some(&(c, m)) => (n.cpu_pct, n.mem, n.totals_from) = (c, m, TotalsFrom::Cgroup),
        None => (n.cpu_pct, n.mem, n.totals_from) = (cpu, mem, TotalsFrom::ProcSum),
    }
    (n, cpu, mem)
}

pub fn build(entries: &[ProcessEntry], cgroup: &Totals) -> UnitNode {
    let mut procs: HashMap<&UnitPath, Vec<&ProcessEntry>> = HashMap::new();
    for e in entries {
        procs.entry(&e.unit).or_default().push(e);
    }
    // BTreeSet order keeps children sorted by path, so the tree is deterministic.
    let mut kids: HashMap<UnitPath, Vec<UnitPath>> = HashMap::new();
    for p in node_paths(entries).into_iter().filter(|p| p.0.len() > 1) {
        kids.entry(UnitPath(p.0[..p.0.len() - 1].to_vec()))
            .or_default()
            .push(p);
    }
    node(
        &Ctx {
            procs,
            kids,
            cgroup,
        },
        &UnitPath::root(),
    )
    .0
}

#[cfg(test)]
pub fn entry(pid: u32, unit: &str, cpu: f32, rss: u64) -> ProcessEntry {
    ProcessEntry {
        pid,
        start_ticks: pid as u64,
        name: format!("p{pid}"),
        cmdline: format!("p{pid}"),
        uid: 1000,
        state: 'S',
        cpu_pct: cpu,
        rss,
        nice: 0,
        unit: UnitPath::parse(unit),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(n: &UnitNode, seen: &mut Vec<u32>) {
        assert_eq!(
            n.nprocs as usize,
            n.pids.len() + n.children.iter().map(|c| c.nprocs as usize).sum::<usize>()
        );
        seen.extend(&n.pids);
        n.children.iter().for_each(|c| count(c, seen));
    }

    #[test]
    fn counts_and_membership_hold_and_proc_sums_roll_up() {
        // BL-004: nprocs = own pids + children, every pid in exactly one node.
        let e = [
            entry(1, "/init.scope", 1.0, 10),
            entry(2, "/system.slice/a.service", 2.0, 20),
            entry(3, "/system.slice/a.service", 3.0, 30),
            entry(4, "/system.slice/b.service", 4.0, 40),
            entry(5, "/", 5.0, 50),
        ];
        let t = build(&e, &Totals::new());
        let mut seen = Vec::new();
        count(&t, &mut seen);
        seen.sort_unstable();
        assert_eq!((t.nprocs, seen), (5, vec![1, 2, 3, 4, 5]));
        let sys = t
            .children
            .iter()
            .find(|c| c.path.name() == "system.slice")
            .unwrap();
        assert_eq!(
            (sys.nprocs, sys.cpu_pct, sys.mem, sys.totals_from),
            (3, 9.0, 90, TotalsFrom::ProcSum)
        );
        assert_eq!(
            t.children.iter().map(|c| c.path.name()).collect::<Vec<_>>(),
            ["init.scope", "system.slice"]
        );
    }

    #[test]
    fn cgroup_totals_override_the_sum_only_where_present() {
        let e = [
            entry(2, "/system.slice/a.service", 2.0, 20),
            entry(4, "/system.slice/b.service", 4.0, 40),
        ];
        let cg = Totals::from([(UnitPath::parse("/system.slice/a.service"), (7.5, 999))]);
        let t = build(&e, &cg);
        let sys = &t.children[0];
        let (a, b) = (&sys.children[0], &sys.children[1]);
        assert_eq!(
            (a.cpu_pct, a.mem, a.totals_from),
            (7.5, 999, TotalsFrom::Cgroup)
        );
        assert_eq!(
            (b.cpu_pct, b.mem, b.totals_from),
            (4.0, 40, TotalsFrom::ProcSum)
        );
        assert_eq!(
            (sys.cpu_pct, sys.totals_from),
            (6.0, TotalsFrom::ProcSum),
            "parent sums processes, not children's cgroup values"
        );
    }
}
