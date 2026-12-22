//! cgroup v2 group totals from `cpu.stat` and `memory.current` (BL-003), v1 detection (TC-018).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::tree::{self, Totals};
use super::{ProcTable, ProcessEntry, UnitPath};
use crate::clock::Now;

/// Unified hierarchy mounted? `cgroup.controllers` exists only at a v2 root.
pub fn is_v2(root: &Path) -> bool {
    root.join("cgroup.controllers").exists()
}

fn dir_of(root: &Path, p: &UnitPath) -> PathBuf {
    p.0.iter()
        .filter(|c| !c.is_empty())
        .fold(root.to_path_buf(), |d, c| d.join(c))
}

fn usage_usec(dir: &Path) -> Option<u64> {
    fs::read_to_string(dir.join("cpu.stat"))
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("usage_usec ")?.trim().parse().ok())
}

fn mem_current(dir: &Path) -> Option<u64> {
    fs::read_to_string(dir.join("memory.current"))
        .ok()?
        .trim()
        .parse()
        .ok()
}

#[derive(Default)]
pub struct CgroupReader {
    prev: HashMap<UnitPath, (u64, Instant)>,
}

impl CgroupReader {
    /// Both values must be readable for a group to use cgroup totals; otherwise the caller sums
    /// processes. The first sight of a group has no delta yet and reports 0 % CPU. Each group is
    /// stamped right after its own `cpu.stat` read: a pass over hundreds of groups takes tens of
    /// milliseconds and its length varies, so one stamp for the pass would skew busy groups.
    pub fn totals(
        &mut self,
        root: &Path,
        paths: impl Iterator<Item = UnitPath>,
        now: Now,
    ) -> Totals {
        let mut seen = HashMap::new();
        let mut out = Totals::new();
        for p in paths {
            let dir = dir_of(root, &p);
            let Some(usage) = usage_usec(&dir) else {
                continue;
            };
            let at = now();
            let Some(mem) = mem_current(&dir) else {
                continue;
            };
            let cpu = match self.prev.get(&p) {
                Some((before, t)) if at > *t => {
                    let secs = (at - *t).as_secs_f64();
                    usage.saturating_sub(*before) as f64 / 1e6 / secs * 100.0
                }
                _ => 0.0,
            };
            seen.insert(p.clone(), (usage, at));
            out.insert(p, (cpu as f32, mem));
        }
        self.prev = seen;
        out
    }

    /// With v1 or no unified hierarchy the table is flat: every process in the root unit.
    pub fn table(&mut self, mut entries: Vec<ProcessEntry>, root: &Path, now: Now) -> ProcTable {
        let v2 = is_v2(root);
        if !v2 {
            entries.iter_mut().for_each(|e| e.unit = UnitPath::root());
        }
        let totals = if v2 {
            self.totals(root, tree::node_paths(&entries).into_iter(), now)
        } else {
            Totals::new()
        };
        let tree = tree::build(&entries, &totals);
        ProcTable {
            entries,
            tree,
            cgroup_v2: v2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::TotalsFrom;
    use super::super::tree::entry;
    use super::*;
    use crate::clock;

    fn group(root: &Path, rel: &str, usec: u64, mem: u64) {
        let d = root.join(rel);
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join("cpu.stat"),
            format!("usage_usec {usec}\nuser_usec 1\nsystem_usec 1\n"),
        )
        .unwrap();
        fs::write(d.join("memory.current"), format!("{mem}\n")).unwrap();
    }

    #[test]
    fn cpu_is_usage_delta_over_measured_dt_and_v1_is_flat() {
        // TC-017/018: 650000 us in 1.3 s is 50 %; without cgroup.controllers the list is flat.
        let root = std::env::temp_dir().join(format!("pulse-cg-{}", std::process::id()));
        group(&root, "system.slice/a.service", 1_000_000, 4096);
        fs::write(root.join("cgroup.controllers"), "cpu memory\n").unwrap();
        let e = vec![entry(7, "/system.slice/a.service", 1.0, 10)];
        let mut r = CgroupReader::default();
        let base = Instant::now();
        let at = |s: f64| clock::scripted(base, &[s, s + 0.01, s + 0.02]);
        let first = r.table(e.clone(), &root, &mut at(0.0));
        assert!(first.cgroup_v2 && first.tree.children[0].children[0].cpu_pct == 0.0);
        group(&root, "system.slice/a.service", 1_650_000, 8192);
        let t = r.table(e.clone(), &root, &mut at(1.3));
        let a = &t.tree.children[0].children[0];
        assert_eq!((a.totals_from, a.mem), (TotalsFrom::Cgroup, 8192));
        assert!((a.cpu_pct - 50.0).abs() < 1e-3, "{}", a.cpu_pct);
        assert_eq!(
            t.tree.totals_from,
            TotalsFrom::ProcSum,
            "root has no memory.current here"
        );
        fs::remove_file(root.join("cgroup.controllers")).unwrap();
        let flat = r.table(e, &root, &mut at(2.0));
        assert!(!flat.cgroup_v2 && flat.tree.children.is_empty() && flat.tree.pids == [7]);
        fs::remove_dir_all(&root).unwrap();
    }

    // CT-001 1.2: a slow scan delays the second read of `c` by 0.7 s. `a` and `b` ran at 100 %
    // between their own reads (1.5 s), `c` at 200 % between its own (2.2 s). Timing all three from
    // the cycle start would read `c` as 4.4 / 1.5 = 293 %.
    #[test]
    fn each_group_is_timed_by_its_own_read() {
        let root = std::env::temp_dir().join(format!("pulse-cg2-{}", std::process::id()));
        let units = ["a", "b", "c"].map(|n| format!("system.slice/{n}.service"));
        let entries: Vec<_> = (1..)
            .zip(&units)
            .map(|(i, u)| entry(i, &format!("/{u}"), 1.0, 1))
            .collect();
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("cgroup.controllers"), "cpu memory\n").unwrap();
        units.iter().for_each(|u| group(&root, u, 1_000_000, 4096));
        let base = Instant::now();
        let mut r = CgroupReader::default();
        r.table(
            entries.clone(),
            &root,
            &mut clock::scripted(base, &[0.0, 0.1, 0.2]),
        );
        for (u, extra) in units.iter().zip([1_500_000, 1_500_000, 4_400_000]) {
            group(&root, u, 1_000_000 + extra, 4096);
        }
        let t = r.table(entries, &root, &mut clock::scripted(base, &[1.5, 1.6, 2.4]));
        let cpu: Vec<f32> = t.tree.children[0]
            .children
            .iter()
            .map(|n| n.cpu_pct)
            .collect();
        for (got, want) in cpu.iter().zip([100.0, 100.0, 200.0]) {
            assert!((got - want).abs() < 0.01, "{cpu:?}");
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn real_fixture_group_parses() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cgroup");
        assert!(usage_usec(&dir).is_some() && mem_current(&dir).is_some());
    }
}
