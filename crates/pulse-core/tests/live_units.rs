//! B-3 unit CPU against the kernel cgroup counters on the live host.

use std::time::{Duration, Instant};

use pulse_core::sampler::{Sampler, SamplerConfig};

fn usage_usec(path: &str) -> Option<f64> {
    let p = format!("/sys/fs/cgroup{path}/cpu.stat");
    let s = std::fs::read_to_string(p).ok()?;
    s.lines()
        .find_map(|l| l.strip_prefix("usage_usec ")?.trim().parse().ok())
}

fn units(n: &pulse_core::procs::UnitNode, out: &mut Vec<(String, f32)>) {
    if n.totals_from == pulse_core::procs::TotalsFrom::Cgroup {
        out.push((n.path.to_string(), n.cpu_pct));
    }
    n.children.iter().for_each(|c| units(c, out));
}
/// Group CPU against the same kernel counters (B-3). `sample()` reads the counters at some
/// instant inside the span the test brackets with its own reads, so the reference is the range of
/// rates those brackets allow, widened by 2 pp plus 1 %. A fixed read after the cycle is not
/// enough: on a busy host with a unit using 2-3 cores a few ms of skew is several points.
#[test]
fn live_unit_cpu_matches_cgroup_counters() {
    use pulse_core::VisibleSet;
    let mut s = Sampler::new(SamplerConfig::default()).unwrap();
    s.set_visible(VisibleSet {
        processes: true,
        ..VisibleSet::default()
    });
    s.sample();
    let mut paths = Vec::new();
    units(&s.latest().procs.as_ref().unwrap().tree, &mut paths);
    let paths: Vec<String> = paths.into_iter().map(|(p, _)| p).collect();
    let read = || -> (Instant, Vec<Option<f64>>) {
        (
            Instant::now(),
            paths.iter().map(|p| usage_usec(p)).collect(),
        )
    };

    let (t0_before, u0_before) = read();
    s.sample();
    let (t0_after, u0_after) = read();
    std::thread::sleep(Duration::from_millis(1500));
    let (t1_before, u1_before) = read();
    s.sample();
    let (t1_after, u1_after) = read();

    let rate = |a: (Instant, f64), b: (Instant, f64)| {
        (b.1 - a.1) / 1e6 / (b.0 - a.0).as_secs_f64() * 100.0
    };
    let mut now = Vec::new();
    units(&s.latest().procs.as_ref().unwrap().tree, &mut now);
    let (mut compared, mut worst) = (0, 0.0f64);
    for (path, pct) in now {
        let Some(i) = paths.iter().position(|p| *p == path) else {
            continue;
        };
        let pick = |u: &Vec<Option<f64>>| u[i];
        let (Some(a0), Some(a1), Some(b0), Some(b1)) = (
            pick(&u0_before),
            pick(&u0_after),
            pick(&u1_before),
            pick(&u1_after),
        ) else {
            continue;
        };
        let rates = [
            rate((t0_before, a0), (t1_before, b0)),
            rate((t0_before, a0), (t1_after, b1)),
            rate((t0_after, a1), (t1_before, b0)),
            rate((t0_after, a1), (t1_after, b1)),
        ];
        let lo = rates.iter().copied().fold(f64::MAX, f64::min);
        let hi = rates.iter().copied().fold(f64::MIN, f64::max);
        let tol = 2.0 + hi.abs() * 0.01;
        let pct = f64::from(pct);
        compared += 1;
        worst = worst.max((lo - pct).max(pct - hi).max(0.0));
        assert!(
            pct >= lo - tol && pct <= hi + tol,
            "{path}: pulse {pct} vs counters {lo}..{hi}"
        );
    }
    eprintln!("unit cpu: compared={compared} worst_outside_bracket={worst:.2}pp");
    assert!(compared > 10);
}
