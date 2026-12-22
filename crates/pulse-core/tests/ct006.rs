//! PLS-WHY-CT-006: the diagnostic read set is the allow-list of FR-004 and needs no privilege.

use std::fs;
use std::path::{Path, PathBuf};

use pulse_core::diag::cgroup_probe::Prober;
use pulse_core::diag::{Avail, Roots, Source, read_sample};

fn fixture(case: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/diag")
        .join(case)
}

fn roots(dir: &Path) -> Roots {
    Roots {
        proc: dir.join("proc"),
        sys: dir.join("sys"),
        cgroup: dir.join("cgroup"),
    }
}

/// FR-004 as path rules, relative to a fixture root that holds `proc/`, `sys/` and `cgroup/`.
fn allowed(rel: &str) -> bool {
    let p: Vec<&str> = rel.split('/').collect();
    let last = *p.last().unwrap();
    match p[0] {
        "proc" => match p.get(1).copied() {
            Some("pressure") => p.len() == 3,
            Some("vmstat" | "interrupts" | "softirqs" | "modules") => p.len() == 2,
            Some(pid) if pid.bytes().all(|b| b.is_ascii_digit()) => {
                p.len() == 3 && matches!(last, "stat" | "statm" | "io")
            }
            _ => false,
        },
        "cgroup" => matches!(
            last,
            "cpu.pressure"
                | "memory.pressure"
                | "io.pressure"
                | "memory.swap.current"
                | "cgroup.procs"
        ),
        "sys" => {
            let s = p[1..].join("/");
            (s.starts_with("devices/system/cpu/")
                && (s.contains("/thermal_throttle/")
                    || s.contains("/cpufreq/")
                    || s.ends_with("intel_pstate/no_turbo")))
                || (s.starts_with("block/") && (last == "stat" || s.contains("/queue/")))
                || (s.starts_with("class/drm/card")
                    && (s.contains("/device/") || s.contains("/gt/")))
                || (s.starts_with("module/") && last == "version")
        }
        _ => false,
    }
}

fn copy_allowed(from: &Path, to: &Path, root: &Path) -> usize {
    let mut kept = 0;
    for e in fs::read_dir(from).unwrap().flatten() {
        let path = e.path();
        if path.is_dir() {
            kept += copy_allowed(&path, &to.join(e.file_name()), root);
        } else if allowed(path.strip_prefix(root).unwrap().to_str().unwrap()) {
            fs::create_dir_all(to).unwrap();
            fs::copy(&path, to.join(e.file_name())).unwrap();
            kept += 1;
        }
    }
    kept
}

#[test]
fn a_tree_cut_down_to_the_allow_list_reads_the_same() {
    for case in [
        "busy-cpu",
        "busy-mem",
        "calm",
        "amd-gpu",
        "intel-gpu",
        "held-back",
        "throttled",
    ] {
        let full = fixture(case);
        let cut = std::env::temp_dir().join(format!("pulse-ct006-{case}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&cut);
        let kept = copy_allowed(&full, &cut, &full);
        assert!(kept > 0, "{case}: nothing is allowed?");
        let (a, mut b) = (
            read_sample(&roots(&full), &mut Prober::default()),
            read_sample(&roots(&cut), &mut Prober::default()),
        );
        b.at = a.at;
        let _ = fs::remove_dir_all(&cut);
        assert_eq!(a, b, "{case}: a read left the allow-list");
    }
}

#[test]
fn the_allow_list_excludes_what_it_should() {
    assert!(allowed("proc/pressure/cpu"));
    assert!(allowed("proc/4001/io"));
    assert!(!allowed("proc/4001/cmdline"));
    assert!(!allowed("proc/4001/environ"));
    assert!(!allowed("proc/kallsyms"));
    assert!(!allowed("sys/class/net/eth0/address"));
}

#[test]
fn calm_fixture_reads_everything_but_the_gpu() {
    let s = read_sample(&roots(&fixture("calm")), &mut Prober::default());
    assert!(s.psi.ok().is_some() && s.vm.ok().is_some() && s.irq.ok().is_some());
    assert!(s.throttle.ok().is_some() && s.freq.ok().is_some() && s.blocks.ok().is_some());
    assert_eq!(s.gpu, Avail::Unavailable(Source::Gpu));
    assert_eq!(s.culprits, Avail::Ok(Vec::new()));
}

#[test]
fn a_host_that_exposes_nothing_marks_every_source_unavailable() {
    let s = read_sample(&roots(&fixture("bare")), &mut Prober::default());
    let missing: Vec<Source> = [
        s.psi.missing(),
        s.vm.missing(),
        s.irq.missing(),
        s.throttle.missing(),
        s.freq.missing(),
        s.blocks.missing(),
        s.gpu.missing(),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert_eq!(missing.len(), 7);
}

#[test]
fn no_diag_code_path_can_escalate_privilege() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/diag");
    let mut stack = vec![dir];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && p.file_name().is_some_and(|n| n != "tests.rs")
            {
                let text = fs::read_to_string(&p).unwrap();
                for bad in ["sudo", "pkexec", "setuid", "Command::new", "doas"] {
                    assert!(!text.contains(bad), "{} mentions {bad}", p.display());
                }
            }
        }
    }
}
