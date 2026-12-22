//! CT-001 on fixture roots: measured-dt CPU (TC-003), missing sources (TC-008), lazy scan.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use pulse_core::sampler::{Sampler, SamplerConfig};
use pulse_core::{Snapshot, VisibleSet};

fn cfg(proc_root: PathBuf, sys_root: PathBuf) -> SamplerConfig {
    SamplerConfig {
        interval: Duration::from_millis(500),
        history_cap: 300,
        procfs_root: proc_root,
        sysfs_root: sys_root,
    }
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pulse-ct001-{tag}-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn snapshot_crosses_threads() {
    fn needs<T: Send + Sync>() {}
    needs::<Snapshot>();
}

#[test]
fn cpu_percent_is_busy_delta_over_total_delta_to_a_tenth_of_a_point() {
    // TC-003. Fields: user nice system idle iowait irq softirq steal.
    let root = scratch("cpu");
    fs::write(
        root.join("stat"),
        "cpu  1000 0 500 8000 500 0 0 0 0 0\ncpu0 1000 0 500 8000 500 0 0 0 0 0\n",
    )
    .unwrap();
    let mut s = Sampler::new(cfg(root.clone(), root.clone())).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    fs::write(
        root.join("stat"),
        "cpu  1300 0 600 8500 500 0 0 0 0 0\ncpu0 1300 0 600 8500 500 0 0 0 0 0\n",
    )
    .unwrap();
    let snap = s.sample();
    // busy = 300 + 100, total = 300 + 100 + 500.
    let want = 400.0 / 900.0 * 100.0;
    assert!(snap.cpu.fresh);
    assert!(
        (snap.cpu.total_pct as f64 - want).abs() < 0.1,
        "{}",
        snap.cpu.total_pct
    );
    assert!((snap.cpu.per_core[0].pct as f64 - want).abs() < 0.1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn empty_roots_yield_empty_samples_not_panics_or_errors() {
    // TC-008: every source missing; each cycle still returns a snapshot, nothing is shown.
    let root = scratch("empty");
    let mut s = Sampler::new(cfg(root.clone(), root.clone())).unwrap();
    s.set_visible(VisibleSet {
        processes: true,
        ..VisibleSet::default()
    });
    for _ in 0..3 {
        let snap = s.sample();
        assert!(snap.temps.is_empty() && snap.battery.is_none() && snap.gpu.is_none());
        assert!(snap.disks.is_empty() && snap.nets.is_empty() && snap.fs.is_empty());
        assert_eq!(snap.mem.total, 0);
        assert!(snap.procs.as_ref().is_some_and(|p| p.entries.is_empty()));
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn hidden_process_panel_means_no_scan_and_no_table() {
    let fx = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let (p, y) = (
        PathBuf::from(fx).join("proc"),
        PathBuf::from(fx).join("sys"),
    );
    let mut s = Sampler::with_statvfs(cfg(p, y), |_| None).unwrap();
    for _ in 0..3 {
        assert!(s.sample().procs.is_none());
    }
    assert_eq!(s.process_scans(), 0);
    s.set_visible(VisibleSet {
        processes: true,
        ..VisibleSet::default()
    });
    assert!(s.sample().procs.is_some());
    assert_eq!(s.process_scans(), 1);
}
