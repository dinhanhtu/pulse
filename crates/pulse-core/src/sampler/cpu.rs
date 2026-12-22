//! `/proc/stat` tick deltas -> percentages (BL-001), cpufreq per core on request.

use std::fs;
use std::path::Path;

use crate::snapshot::{CoreSample, CpuSample};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Ticks {
    busy: u64,
    total: u64,
}

/// Parsed `cpu`/`cpuN` lines: the aggregate first, then `(index, ticks)` per core.
struct Parsed {
    all: Ticks,
    cores: Vec<(u16, Ticks)>,
}

fn parse(text: &str) -> Option<Parsed> {
    let mut all = None;
    let mut cores = Vec::new();
    for line in text.lines() {
        let mut it = line.split_ascii_whitespace();
        let Some(name) = it.next().filter(|n| n.starts_with("cpu")) else {
            continue;
        };
        let v: Vec<u64> = it.take(8).filter_map(|x| x.parse().ok()).collect();
        if v.len() < 5 {
            continue;
        }
        // user nice system idle iowait irq softirq steal: idle time is idle + iowait.
        let total: u64 = v.iter().sum();
        let t = Ticks {
            busy: total - v[3] - v[4],
            total,
        };
        match name[3..].parse::<u16>() {
            Ok(i) => cores.push((i, t)),
            Err(_) if name == "cpu" => all = Some(t),
            Err(_) => {}
        }
    }
    Some(Parsed { all: all?, cores })
}

fn pct(prev: Ticks, now: Ticks) -> Option<f32> {
    let total = now.total.checked_sub(prev.total).filter(|t| *t > 0)?;
    let busy = now.busy.saturating_sub(prev.busy);
    Some((busy as f64 * 100.0 / total as f64).clamp(0.0, 100.0) as f32)
}

#[derive(Default)]
pub struct CpuReader {
    prev: Option<(Ticks, Vec<(u16, Ticks)>)>,
}

impl CpuReader {
    /// `detail` adds the per-core frequency (BL-008: only read while the card is expanded).
    pub fn read(&mut self, proc_root: &Path, sys_root: &Path, detail: bool) -> CpuSample {
        let Some(now) = fs::read_to_string(proc_root.join("stat"))
            .ok()
            .and_then(|t| parse(&t))
        else {
            return CpuSample::default();
        };
        let prev = self.prev.replace((now.all, now.cores.clone()));
        let total = prev.as_ref().and_then(|(a, _)| pct(*a, now.all));
        let per_core = now
            .cores
            .iter()
            .map(|(i, t)| {
                let before = prev
                    .as_ref()
                    .and_then(|(_, c)| c.iter().find(|(j, _)| j == i));
                CoreSample {
                    pct: before.and_then(|(_, b)| pct(*b, *t)).unwrap_or(0.0),
                    freq_khz: detail.then(|| freq(sys_root, *i)).flatten(),
                }
            })
            .collect();
        CpuSample {
            total_pct: total.unwrap_or(0.0),
            per_core,
            fresh: total.is_some(),
        }
    }
}

fn freq(sys_root: &Path, cpu: u16) -> Option<u32> {
    let p = sys_root.join(format!(
        "devices/system/cpu/cpu{cpu}/cpufreq/scaling_cur_freq"
    ));
    fs::read_to_string(p).ok()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `[user, system, idle]` per line; one aggregate line, one core line.
    fn stat(all: [u64; 3], c0: [u64; 3]) -> String {
        let l = |n: &str, v: [u64; 3]| format!("{n} {} 0 {} {} 0 0 0 0 0 0\n", v[0], v[1], v[2]);
        format!("{}{}", l("cpu ", all), l("cpu0", c0))
    }

    #[test]
    fn percent_is_busy_delta_over_total_delta() {
        // TC-003: 1 s apart, core0 gains 30 user + 10 system busy and 60 idle ticks -> 40 %.
        let a = parse(&stat([100, 50, 850], [100, 50, 850])).unwrap();
        let b = parse(&stat([130, 60, 910], [130, 60, 910])).unwrap();
        let got = pct(a.cores[0].1, b.cores[0].1).unwrap();
        assert!((got - 40.0).abs() < 0.1, "{got}");
        assert!((pct(a.all, b.all).unwrap() - 40.0).abs() < 0.1);
    }

    #[test]
    fn iowait_counts_as_idle_and_steal_as_busy() {
        let a = parse("cpu 0 0 0 100 100 0 0 0\n").unwrap();
        let b = parse("cpu 0 0 0 150 150 0 0 100\n").unwrap();
        // total delta 200 (50 idle + 50 iowait + 100 steal), busy delta 100.
        assert!((pct(a.all, b.all).unwrap() - 50.0).abs() < 0.1);
    }

    #[test]
    fn real_fixture_parses_every_core_and_first_sample_is_not_fresh() {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"));
        let mut r = CpuReader::default();
        let first = r.read(&root.join("proc"), &root.join("sys"), true);
        assert_eq!(first.per_core.len(), 16);
        assert!(!first.fresh);
        assert_eq!(first.per_core[0].freq_khz, Some(2149330));
        let second = r.read(&root.join("proc"), &root.join("sys"), false);
        assert!(
            !second.fresh,
            "identical counters give no delta, so no value"
        );
        assert_eq!(
            second.per_core[0].freq_khz, None,
            "frequency only with detail"
        );
    }
}
