use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::diag::types::{PsiLine, PsiPair};
use crate::procs::UnitPath;

fn fixture(case: &str) -> Roots {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/diag")
        .join(case);
    Roots {
        proc: d.join("proc"),
        sys: d.join("sys"),
        cgroup: d.join("cgroup"),
    }
}

fn psi(cpu: f32, mem: f32, io: f32) -> SysPsi {
    let p = |v| PsiPair {
        some: PsiLine {
            avg10: v,
            total_us: 0,
        },
        full: None,
    };
    SysPsi {
        cpu: p(cpu),
        memory: p(mem),
        io: p(io),
    }
}

/// A scratch cgroup tree: `(unit path, cpu some avg10)`; the other two files are zero.
struct Tree(PathBuf);

impl Tree {
    fn new(tag: &str, units: &[(&str, f32)]) -> Self {
        let root = std::env::temp_dir().join(format!("pulse-probe-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (u, v) in units {
            let d = root.join("cg").join(u);
            fs::create_dir_all(&d).unwrap();
            for (res, val) in [("cpu", *v), ("memory", 0.0), ("io", 0.0)] {
                let text = format!("some avg10={val:.2} avg60=0.00 avg300=0.00 total=0\n");
                fs::write(d.join(format!("{res}.pressure")), text).unwrap();
            }
        }
        fs::create_dir_all(root.join("proc")).unwrap();
        Self(root)
    }

    fn roots(&self) -> Roots {
        Roots {
            proc: self.0.join("proc"),
            sys: self.0.join("sys"),
            cgroup: self.0.join("cg"),
        }
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cpu_descent_follows_the_heaviest_child_to_the_leaf() {
    let mut p = Prober::default();
    let got = p.probe(&fixture("busy-cpu"), &psi(55.0, 0.0, 0.0));
    let probes = got.ok().unwrap();
    assert_eq!(probes.len(), 1);
    assert_eq!(probes[0].resource, Resource::Cpu);
    assert_eq!(
        probes[0].unit,
        UnitPath::parse("/user.slice/app-sample.scope")
    );
    assert_eq!(probes[0].unit_some10, 50.0);
    assert!(probes[0].top.is_none(), "a tick delta needs two reads");
}

#[test]
fn second_probe_names_the_process_with_the_largest_tick_delta() {
    let src = fixture("busy-cpu");
    let t = Tree::new("ticks", &[]);
    copy_dir(&src.proc, &t.0.join("proc"));
    copy_dir(&src.cgroup, &t.0.join("cg"));
    let mut p = Prober::default();
    let _ = p.probe(&t.roots(), &psi(55.0, 0.0, 0.0));
    let stat = t.0.join("proc/4001/stat");
    let text = fs::read_to_string(&stat)
        .unwrap()
        .replacen(" 900 100 ", " 950 100 ", 1);
    fs::write(&stat, text).unwrap();
    let got = p.probe(&t.roots(), &psi(55.0, 0.0, 0.0));
    let top = got.ok().unwrap()[0].top.clone().unwrap();
    assert_eq!((top.comm.as_str(), top.measure), ("worker-a", 50.0));
}

#[test]
fn memory_probe_names_unit_swap_and_the_largest_resident_process() {
    let mut p = Prober::default();
    let got = p.probe(&fixture("busy-mem"), &psi(0.0, 35.0, 0.0));
    let c = got.ok().unwrap()[0].clone();
    assert_eq!(c.unit, UnitPath::parse("/system.slice/svc-a.service"));
    assert_eq!(c.unit_swap_bytes, Some(52_428_800));
    let top = c.top.unwrap();
    assert_eq!(top.comm, "svc-a-main");
    assert_eq!(top.measure, 300_000.0 * rustix::param::page_size() as f64);
}

#[test]
fn nothing_over_threshold_means_no_probe_and_no_reads() {
    let mut p = Prober::default();
    assert_eq!(
        p.probe(&fixture("calm"), &psi(1.0, 0.0, 1.0)),
        Avail::Ok(Vec::new())
    );
    assert_eq!(p.last_reads, 0);
}

#[test]
fn descent_stops_where_no_child_holds_half_the_parent() {
    let t = Tree::new("half", &[("a", 54.0), ("a/x", 20.0), ("a/y", 19.0)]);
    let got = Prober::default().probe(&t.roots(), &psi(55.0, 0.0, 0.0));
    assert_eq!(got.ok().unwrap()[0].unit, UnitPath::parse("/a"));
}

#[test]
fn descent_stops_below_the_entry_threshold() {
    let t = Tree::new("entry", &[("a", 54.0), ("a/x", 15.0)]);
    let got = Prober::default().probe(&t.roots(), &psi(55.0, 0.0, 0.0));
    assert_eq!(got.ok().unwrap()[0].unit, UnitPath::parse("/a"));
}

#[test]
fn depth_is_bounded() {
    let deep = "d/d/d/d/d/d/d/d/d/d";
    let mut units = vec![];
    let mut path = String::new();
    for part in deep.split('/') {
        path = if path.is_empty() {
            part.to_owned()
        } else {
            format!("{path}/{part}")
        };
        units.push(path.clone());
    }
    let list: Vec<(&str, f32)> = units.iter().map(|u| (u.as_str(), 50.0)).collect();
    let t = Tree::new("deep", &list);
    let got = Prober::default().probe(&t.roots(), &psi(55.0, 0.0, 0.0));
    // leading empty component plus six levels
    assert_eq!(got.ok().unwrap()[0].unit.0.len(), MAX_DEPTH + 1);
}

#[test]
fn reads_are_bounded_on_a_wide_tree() {
    let names: Vec<String> = (0..120).map(|n| format!("u{n:03}")).collect();
    let list: Vec<(&str, f32)> = names.iter().map(|n| (n.as_str(), 5.0)).collect();
    let t = Tree::new("wide", &list);
    let mut p = Prober::default();
    let _ = p.probe(&t.roots(), &psi(55.0, 55.0, 55.0));
    assert_eq!(p.last_reads, MAX_READS);
}

#[test]
fn no_pressure_files_in_the_tree_is_unavailable() {
    let t = Tree::new("none", &[]);
    fs::create_dir_all(t.0.join("cg/unit")).unwrap();
    let got = Prober::default().probe(&t.roots(), &psi(55.0, 0.0, 0.0));
    assert_eq!(got, Avail::Unavailable(Source::CgroupPsi));
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let dest = to.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}
