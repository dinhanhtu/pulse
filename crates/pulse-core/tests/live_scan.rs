//! CT-001 latency budget (amended, ADR-003): a cycle with the process scan costs at most 20 ms
//! of CPU for about 400 processes, scaled linearly for more. CPU time, not wall time: on a
//! loaded host wall time measures the scheduler.

use std::time::Duration;

use pulse_core::VisibleSet;
use pulse_core::sampler::{Sampler, SamplerConfig};

fn thread_cpu() -> Duration {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    let ns = s.split_whitespace().next().and_then(|v| v.parse().ok());
    Duration::from_nanos(ns.unwrap_or(0))
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing budget is for release builds: cargo test --release"
)]
fn scan_cycle_stays_within_20_ms_per_400_processes() {
    let mut s = Sampler::new(SamplerConfig::default()).unwrap();
    s.set_visible(VisibleSet {
        processes: true,
        ..VisibleSet::default()
    });
    s.sample(); // fills the static cache, so it is not a steady-state cost
    let mut costs = Vec::new();
    let mut procs = 0;
    for _ in 0..5 {
        std::thread::sleep(Duration::from_millis(600));
        let c0 = thread_cpu();
        let snap = s.sample();
        costs.push(thread_cpu() - c0);
        procs = snap.procs.as_ref().map_or(0, |p| p.entries.len());
    }
    costs.sort();
    let median = costs[costs.len() / 2];
    let budget = Duration::from_millis(20).mul_f64((procs as f64 / 400.0).max(1.0));
    eprintln!(
        "scan cycle: processes={procs} median_cpu={median:?} budget={budget:?} all={costs:?}"
    );
    assert!(procs > 0);
    assert!(
        median <= budget,
        "median {median:?} over {budget:?} for {procs} processes"
    );
}
