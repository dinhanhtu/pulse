use super::*;
use std::fs;

/// CT-001 1.2 end to end: the clock is called once per cycle for `dt`, once for `at` and once by
/// the net read, 2 s apart each. Between the two net reads lie 6 s, between the two cycle starts
/// 4 s, and the rate must use the 6.
#[test]
fn a_rate_uses_the_time_between_its_own_two_reads_not_the_cycle_interval() {
    let root = std::env::temp_dir().join(format!("pulse-clock-{}", std::process::id()));
    fs::create_dir_all(root.join("net")).unwrap();
    let put = |rx: u64| {
        let line = format!("  eth0: {rx} 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0\n");
        fs::write(root.join("net/dev"), line).unwrap();
    };
    let cfg = SamplerConfig {
        interval: Duration::from_secs(1),
        history_cap: 300,
        procfs_root: root.clone(),
        sysfs_root: root.clone(),
    };
    let (base, mut n) = (Instant::now(), 0.0);
    let clock = Box::new(move || {
        n += 2.0;
        base + Duration::from_secs_f64(n)
    });
    put(1_000);
    let mut s = Sampler::with_clock(cfg, |_| None, clock).unwrap();
    put(7_000);
    let snap = s.sample();
    assert_eq!(snap.dt, Duration::from_secs(4));
    let eth = snap.nets.iter().find(|i| i.iface == "eth0").unwrap();
    assert!((eth.rx_bps - 1_000.0).abs() < 1e-6, "{}", eth.rx_bps);
    fs::remove_dir_all(&root).unwrap();
}
