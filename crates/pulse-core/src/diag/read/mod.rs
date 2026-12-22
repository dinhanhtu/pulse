//! One diagnostic read: every source on its own, each either a value or `Unavailable`.

use std::fs;
use std::path::Path;
use std::time::Instant;

use super::avail::{Avail, Roots};
use super::cgroup_probe::Prober;
use super::types::DiagSample;

pub mod blocks;
pub mod drivers;
pub mod freq;
pub mod gpu;
pub mod irq;
pub mod psi;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_gpu;
pub mod throttle;
pub mod vmstat;

/// Files here are tiny kernel text files; a read that fails is a missing source, not an error.
pub(crate) fn text(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

pub(crate) fn num<T: std::str::FromStr>(path: &Path) -> Option<T> {
    text(path)?.trim().parse().ok()
}

/// `cpu0`, `cpu1`, ... in numeric order (not `cpufreq`, `cpuidle`).
pub(crate) fn cpu_dirs(sys: &Path) -> Vec<std::path::PathBuf> {
    let Ok(dir) = fs::read_dir(sys.join("devices/system/cpu")) else {
        return Vec::new();
    };
    let mut v: Vec<(u32, std::path::PathBuf)> = dir
        .flatten()
        .filter_map(|e| {
            let n = e
                .file_name()
                .to_string_lossy()
                .strip_prefix("cpu")?
                .parse()
                .ok()?;
            Some((n, e.path()))
        })
        .collect();
    v.sort();
    v.into_iter().map(|(_, p)| p).collect()
}

/// Every source once, in a fixed order; the descent runs only for a resource over its entry
/// threshold. `at` is taken after the reads so the interval between two samples is the real one.
pub fn read_sample(roots: &Roots, prober: &mut Prober) -> DiagSample {
    let psi = psi::read_sys(&roots.proc);
    let culprits = match psi.ok() {
        Some(p) => prober.probe(roots, p),
        None => Avail::Ok(Vec::new()),
    };
    DiagSample {
        psi,
        vm: vmstat::read(&roots.proc),
        irq: irq::read(&roots.proc),
        throttle: throttle::read(&roots.sys),
        freq: freq::read(&roots.sys),
        blocks: blocks::read(&roots.sys),
        gpu: gpu::read(&roots.sys),
        culprits,
        cpu_busy_pct: None,
        at: Instant::now(),
    }
}
