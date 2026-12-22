//! CT-001 1.4: while the panel is open the process scan runs every `ceil(2 s / interval)`-th
//! cycle. The clock is scripted per cycle, so "t" below is the time of the cycle, not luck.

use super::*;
use crate::history::SeriesId;
use crate::procs::ProcTable;
use std::fs;

struct Rig {
    s: Sampler,
    ms: Arc<AtomicU64>,
    root: std::path::PathBuf,
    hz: u64,
}

impl Rig {
    fn new(tag: &str, interval_ms: u64) -> Self {
        let root = std::env::temp_dir().join(format!("pulse-cad-{tag}-{}", std::process::id()));
        let cfg = SamplerConfig {
            interval: Duration::from_millis(interval_ms),
            history_cap: 300,
            procfs_root: root.clone(),
            sysfs_root: root.clone(),
        };
        let ms = Arc::new(AtomicU64::new(0));
        let (base, shared) = (Instant::now(), ms.clone());
        let clock = Box::new(move || base + Duration::from_millis(shared.load(Ordering::SeqCst)));
        let hz = rustix::param::clock_ticks_per_second();
        let mut rig = Self {
            s: Sampler::with_clock(cfg, |_| None, clock).unwrap(),
            ms,
            root,
            hz,
        };
        rig.put(0);
        rig.s.set_visible(VisibleSet {
            processes: true,
            ..VisibleSet::default()
        });
        rig
    }

    fn put(&self, ticks: u64) {
        let mem = "MemTotal: 1000 kB\nMemFree: 500 kB\nMemAvailable: 500 kB\nBuffers: 0 kB\nCached: 0 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n";
        fs::create_dir_all(&self.root).unwrap();
        fs::write(self.root.join("meminfo"), mem).unwrap();
        let d = self.root.join("10");
        fs::create_dir_all(&d).unwrap();
        let stat = format!("10 (app) S 1 1 1 0 -1 0 0 0 0 0 {ticks} 0 0 0 20 5 1 0 777 0 100 0\n");
        fs::write(d.join("stat"), stat).unwrap();
        fs::write(d.join("cgroup"), "0::/user.slice/app.service\n").unwrap();
        fs::write(d.join("cmdline"), "app\0").unwrap();
        fs::write(d.join("status"), "Name:\tx\nUid:\t1000\t1000\t1000\t1000\n").unwrap();
    }

    /// One cycle at `t_ms` on the scripted clock.
    fn at(&mut self, t_ms: u64) -> Arc<Snapshot> {
        self.ms.store(t_ms, Ordering::SeqCst);
        self.s.sample()
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Seconds, relative to the first scan, at which a new table appeared.
fn scan_times(rig: &mut Rig, cycles: u64, step_ms: u64) -> Vec<f64> {
    let mut prev: Option<Arc<ProcTable>> = None;
    let mut out = Vec::new();
    let mut first = 0;
    for i in 1..=cycles {
        let t = i * step_ms;
        let table = rig.at(t).procs.clone().expect("a table while open");
        if prev.as_ref().is_none_or(|p| !Arc::ptr_eq(p, &table)) {
            first = if out.is_empty() { t } else { first };
            out.push((t - first) as f64 / 1000.0);
        }
        prev = Some(table);
    }
    out
}

#[test]
fn at_one_second_the_scan_falls_on_t0_t2_t4_and_not_on_t1_t3() {
    // TC-009
    let mut rig = Rig::new("one", 1000);
    assert_eq!(scan_times(&mut rig, 7, 1000), [0.0, 2.0, 4.0, 6.0]);
    assert_eq!(rig.s.process_scans(), 4);
}

#[test]
fn the_cycles_between_scans_repeat_the_table_and_the_history_has_no_gap() {
    let mut rig = Rig::new("hist", 1000);
    let first = rig.at(1000).procs.clone().unwrap();
    let second = rig.at(2000);
    assert!(
        Arc::ptr_eq(&first, second.procs.as_ref().unwrap()),
        "t1 repeats"
    );
    assert_eq!(second.seq, 2, "the cheap sections still run every cycle");
    let third = rig.at(3000);
    assert!(
        !Arc::ptr_eq(&first, third.procs.as_ref().unwrap()),
        "t2 scans"
    );
    let h = rig.s.history();
    let mem = h.series(&SeriesId::MemUsed);
    assert_eq!(mem.len(), 3);
    assert!(mem.iter().all(|e| e.value.is_some()), "no gap");
}

#[test]
fn the_period_is_two_seconds_or_the_interval_when_that_is_longer() {
    for (ms, every) in [
        (500, 4),
        (1000, 2),
        (1500, 2),
        (2000, 1),
        (2500, 1),
        (5000, 1),
    ] {
        let mut rig = Rig::new(&format!("n{ms}"), ms);
        let want = Duration::from_millis(ms * every);
        let cfg = SamplerConfig {
            interval: Duration::from_millis(ms),
            ..SamplerConfig::default()
        };
        assert_eq!(cfg.process_period(), want, "interval {ms} ms");
        let times = scan_times(&mut rig, 9, ms);
        let step = (ms * every) as f64 / 1000.0;
        assert_eq!(times[..3], [0.0, step, 2.0 * step], "interval {ms} ms");
    }
}

#[test]
fn closing_the_panel_restarts_the_count_so_reopening_scans_at_once() {
    let mut rig = Rig::new("reopen", 1000);
    rig.at(1000);
    rig.at(2000);
    rig.s.set_visible(VisibleSet::default());
    assert!(rig.at(3000).procs.is_none(), "nothing while folded");
    rig.s.set_visible(VisibleSet {
        processes: true,
        ..VisibleSet::default()
    });
    let before = rig.s.process_scans();
    assert!(rig.at(4000).procs.is_some());
    assert_eq!(rig.s.process_scans(), before + 1, "the first cycle scans");
}

#[test]
fn the_rate_is_stamped_at_the_real_scans_two_seconds_apart() {
    // 2 s of full-core work between the two scans reads 100 %, not 200 % and not 0 %.
    let mut rig = Rig::new("rate", 1000);
    let first = rig.at(1000).procs.clone().unwrap();
    assert_eq!(first.entries[0].cpu_pct, 0.0, "no earlier read yet");
    rig.put(2 * rig.hz);
    let skipped = rig.at(2000);
    assert!(Arc::ptr_eq(&first, skipped.procs.as_ref().unwrap()));
    let p = &rig.at(3000).procs.clone().unwrap().entries[0];
    assert!((p.cpu_pct - 100.0).abs() < 0.01, "{}", p.cpu_pct);
}
