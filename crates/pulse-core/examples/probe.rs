//! Dev tool, not shipped: runs the sampler on the live host and prints what it saw.
//!
//! `probe [--cycles N] [--interval MS] [--procs] [--cgroups]`
//! One summary line per cycle with the wall cost of `sample()`; `--cgroups` also dumps every cgroup
//! unit with its pids and cpu/mem so the output can be diffed against `systemd-cgls`.
//!
//! `probe --history-check [--cycles N] [--interval MS]` compares the CPU history with /proc/stat read
//! by this file itself (QA-006).

use std::sync::Arc;
use std::time::{Duration, Instant};

use pulse_core::history::SeriesId;
use pulse_core::procs::{ProcTable, UnitNode};
use pulse_core::sampler::{Sampler, SamplerConfig};
use pulse_core::snapshot::VisibleSet;

fn dump(n: &UnitNode, out: &mut Vec<String>) {
    let pids: Vec<String> = n.pids.iter().map(u32::to_string).collect();
    out.push(format!(
        "{}\t{:.2}\t{}\t{:?}\t{}",
        n.path,
        n.cpu_pct,
        n.mem,
        n.totals_from,
        pids.join(" ")
    ));
    n.children.iter().for_each(|c| dump(c, out));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |flag: &str, default: u64| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--floor") {
        // Lower bound for any scan: open + read + close of every stat file, nothing parsed.
        for _ in 0..num("--cycles", 5) {
            let (c0, t0) = (cpu_time(), Instant::now());
            let mut buf = [0u8; 2048];
            let mut n = 0;
            for e in std::fs::read_dir("/proc").unwrap().flatten() {
                if let Ok(mut f) = std::fs::File::open(e.path().join("stat")) {
                    n += std::io::Read::read(&mut f, &mut buf).is_ok() as u32;
                }
            }
            println!(
                "floor files={n} wall={:?} cputime={:?}",
                t0.elapsed(),
                cpu_time() - c0
            );
        }
        return;
    }
    if has("--history-check") {
        return history_check(
            num("--cycles", 30),
            Duration::from_millis(num("--interval", 1000)),
        );
    }
    let cfg = SamplerConfig {
        interval: Duration::from_millis(num("--interval", 1000)),
        ..Default::default()
    };
    let interval = cfg.interval;
    let mut s = Sampler::new(cfg).expect("valid config");
    let procs = has("--procs") || has("--cgroups");
    s.set_visible(VisibleSet {
        cpu_detail: true,
        disks_detail: true,
        net_detail: true,
        processes: procs,
        why_slow: false,
    });
    let mut table: Option<Arc<ProcTable>> = None;
    for _ in 0..num("--cycles", 3) {
        std::thread::sleep(interval);
        let (t, c0) = (Instant::now(), cpu_time());
        let snap = s.sample();
        let (cost, cpu) = (t.elapsed(), cpu_time() - c0);
        println!(
            "seq={} dt={:.3}s wall={}us cputime={}us cpu={:.1}% mem={}/{} disks={} fs={} nets={} procs={} scans={}",
            snap.seq,
            snap.dt.as_secs_f64(),
            cost.as_micros(),
            cpu.as_micros(),
            snap.cpu.total_pct,
            snap.mem.used,
            snap.mem.total,
            snap.disks.len(),
            snap.fs.len(),
            snap.nets.len(),
            snap.procs.as_ref().map_or(0, |p| p.entries.len()),
            s.process_scans(),
        );
        table = snap.procs.clone();
    }
    if let (true, Some(t)) = (has("--cgroups"), table) {
        let mut lines = Vec::new();
        dump(&t.tree, &mut lines);
        println!("cgroup_v2={}\n{}", t.cgroup_v2, lines.join("\n"));
    }
}

/// On-CPU time of this thread: the CT-001 budget is CPU time, and wall time on a loaded
/// machine says more about the scheduler than about the sampler.
fn cpu_time() -> Duration {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    Duration::from_nanos(
        s.split_whitespace()
            .next()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
    )
}

/// Aggregate (busy, total) jiffies from the first line of /proc/stat, parsed here and not by
/// pulse-core, so a parser bug in the sampler cannot also hide in the reference.
fn stat_jiffies() -> (u64, u64) {
    let text = std::fs::read_to_string("/proc/stat").expect("/proc/stat readable");
    let f: Vec<u64> = text
        .lines()
        .next()
        .expect("cpu line")
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    // user nice system idle iowait irq softirq steal; guest time is already inside user/nice.
    let idle = f[3] + f[4];
    let total: u64 = f[..8].iter().sum();
    (total - idle, total)
}

/// Runs `cycles` sampler cycles, reads /proc/stat right before each one, and prints the history's
/// total CPU next to the kernel's own busy share over the same interval.
fn history_check(cycles: u64, interval: Duration) {
    let cfg = SamplerConfig {
        interval,
        ..Default::default()
    };
    let mut s = Sampler::new(cfg).expect("valid config");
    let mut kernel = Vec::new();
    let mut prev = stat_jiffies();
    s.sample();
    for _ in 0..cycles {
        std::thread::sleep(interval);
        let now = stat_jiffies();
        s.sample();
        let (busy, total) = (now.0 - prev.0, now.1 - prev.1);
        kernel.push(100.0 * busy as f64 / total.max(1) as f64);
        prev = now;
    }
    let hist = s.history();
    let series: Vec<f64> = hist
        .series(&SeriesId::CpuTotal)
        .iter()
        .filter_map(|e| e.value.map(f64::from))
        .collect();
    // The first history entry is the baseline cycle with no rate yet.
    let series = &series[series.len().saturating_sub(kernel.len())..];
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let worst = series
        .iter()
        .zip(&kernel)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    println!(
        "cycles={} history_mean={:.2} kernel_mean={:.2} mean_diff={:.2} worst_cycle_diff={:.2}",
        kernel.len(),
        mean(series),
        mean(&kernel),
        (mean(series) - mean(&kernel)).abs(),
        worst
    );
}
