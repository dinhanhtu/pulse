//! Dev tool, not shipped (INFRA-003): the wall cost of each "why slow" source on the live host.
//!
//! `diag_cost [--rounds N]` (default 200) prints, per source, p50 / p95 / max microseconds over N reads (the
//! first read of each is dropped: it warms the page cache the way the first cycle would).
//! `descent` is the cgroup probe run with every pressure forced over its threshold, which is the
//! most it ever reads; `sample` is a whole `read_sample` on the quiet host.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use pulse_core::diag::cgroup_probe::Prober;
use pulse_core::diag::read::{blocks, drivers, freq, gpu, irq, psi, throttle, vmstat};
use pulse_core::diag::{PsiLine, PsiPair, Roots, SysPsi, read_sample};

fn pair(v: f32) -> PsiPair {
    let l = PsiLine {
        avg10: v,
        total_us: 0,
    };
    PsiPair {
        some: l,
        full: Some(l),
    }
}

fn time(rounds: usize, mut f: impl FnMut()) -> (u128, u128, u128) {
    let mut v: Vec<u128> = (0..=rounds)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_micros()
        })
        .skip(1)
        .collect();
    v.sort();
    (v[v.len() / 2], v[v.len() * 95 / 100], v[v.len() - 1])
}

fn main() {
    let rounds = std::env::args()
        .skip_while(|a| a != "--rounds")
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(200);
    let roots = Roots {
        proc: PathBuf::from("/proc"),
        sys: PathBuf::from("/sys"),
        cgroup: PathBuf::from("/sys/fs/cgroup"),
    };
    let hot = SysPsi {
        cpu: pair(90.0),
        memory: pair(90.0),
        io: pair(90.0),
    };
    println!("source\tp50_us\tp95_us\tmax_us");
    let row = |name: &str, t: (u128, u128, u128)| println!("{name}\t{}\t{}\t{}", t.0, t.1, t.2);
    row(
        "psi",
        time(rounds, || {
            black_box(psi::read_sys(&roots.proc));
        }),
    );
    row(
        "vmstat",
        time(rounds, || {
            black_box(vmstat::read(&roots.proc));
        }),
    );
    row(
        "interrupts",
        time(rounds, || {
            black_box(irq::read(&roots.proc));
        }),
    );
    row(
        "throttle",
        time(rounds, || {
            black_box(throttle::read(&roots.sys));
        }),
    );
    row(
        "cpufreq",
        time(rounds, || {
            black_box(freq::read(&roots.sys));
        }),
    );
    row(
        "blocks",
        time(rounds, || {
            black_box(blocks::read(&roots.sys));
        }),
    );
    row(
        "gpu",
        time(rounds, || {
            black_box(gpu::read(&roots.sys));
        }),
    );
    row(
        "drivers_once",
        time(rounds, || {
            black_box(drivers::read(&roots.proc, &roots.sys));
        }),
    );
    let mut p = Prober::default();
    row(
        "descent",
        time(rounds, || {
            black_box(p.probe(&roots, &hot));
        }),
    );
    println!("descent_pressure_files\t{}", p.last_reads);
    let mut q = Prober::default();
    row(
        "sample",
        time(rounds, || {
            black_box(read_sample(&roots, &mut q));
        }),
    );
}
