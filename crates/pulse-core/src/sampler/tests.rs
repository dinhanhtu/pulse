use super::*;
use crate::history::SeriesId;
use std::sync::Mutex;

fn cfg(interval_ms: u64) -> SamplerConfig {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"));
    SamplerConfig {
        interval: Duration::from_millis(interval_ms),
        history_cap: 300,
        procfs_root: root.join("proc"),
        sysfs_root: root.join("sys"),
    }
}

fn sampler(interval_ms: u64) -> Sampler {
    Sampler::with_statvfs(cfg(interval_ms), |_| None).unwrap()
}
#[test]
fn construction_rejects_out_of_range_settings() {
    let bad = |f: fn(&mut SamplerConfig)| {
        let mut c = cfg(1000);
        f(&mut c);
        Sampler::new(c).err()
    };
    assert_eq!(
        bad(|c| c.interval = Duration::from_millis(499)),
        Some(SamplerError::BadInterval)
    );
    assert_eq!(
        bad(|c| c.interval = Duration::from_millis(5001)),
        Some(SamplerError::BadInterval)
    );
    assert_eq!(bad(|c| c.history_cap = 0), Some(SamplerError::BadCap));
    assert_eq!(bad(|c| c.history_cap = 3601), Some(SamplerError::BadCap));
    assert!(bad(|c| c.history_cap = 3600).is_none());
}

#[test]
fn a_cycle_over_fixtures_fills_snapshot_and_history() {
    let mut s = sampler(1000);
    assert_eq!(s.latest().seq, 0, "priming snapshot before the first cycle");
    let snap = s.sample();
    assert_eq!((snap.seq, s.latest().seq), (1, 1));
    assert!(snap.mem.total > 0 && !snap.cpu.per_core.is_empty());
    assert_eq!(s.history().series(&SeriesId::MemUsed).len(), 1);
}

#[test]
fn process_scan_runs_only_while_the_panel_is_visible() {
    // TC-009
    let mut s = sampler(1000);
    for _ in 0..10 {
        assert!(s.sample().procs.is_none());
    }
    assert_eq!(s.process_scans(), 0);
    s.set_visible(VisibleSet {
        processes: true,
        ..Default::default()
    });
    assert!(s.sample().procs.is_some());
    assert_eq!(s.process_scans(), 1);
    s.set_visible(VisibleSet::default());
    assert!(s.sample().procs.is_none());
    assert_eq!(s.process_scans(), 1);
}

#[test]
fn wake_fires_once_per_interval_and_drop_stops_the_thread() {
    // TC-010
    let stamps = Arc::new(Mutex::new(Vec::new()));
    let s = stamps.clone();
    let h = sampler(500).spawn(move || s.lock().unwrap().push(Instant::now()));
    thread::sleep(Duration::from_millis(2300));
    assert!(h.latest().seq >= 3);
    let t = Instant::now();
    drop(h);
    assert!(
        t.elapsed() < Duration::from_millis(200),
        "drop joined promptly"
    );
    let v = stamps.lock().unwrap().clone();
    // 250 ms head start, then every 500 ms: 4 or 5 wakes in 2.3 s, never closer than the interval.
    assert!((4..=5).contains(&v.len()), "{} wakes", v.len());
    assert!(
        v.windows(2)
            .all(|w| w[1] - w[0] >= Duration::from_millis(450)),
        "{v:?}"
    );
    let n = v.len();
    thread::sleep(Duration::from_millis(700));
    assert_eq!(
        stamps.lock().unwrap().len(),
        n,
        "no wake after the handle is dropped"
    );
}
