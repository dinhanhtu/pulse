//! `cpufreq` of every cpu plus the turbo and boost switches.

use std::path::Path;

use super::{cpu_dirs, num, text};
use crate::diag::avail::{Avail, Source};
use crate::diag::types::FreqFacts;

fn flag(path: &Path) -> Option<bool> {
    num::<u8>(path).map(|v| v != 0)
}

pub fn read(sys: &Path) -> Avail<FreqFacts> {
    let cpus = cpu_dirs(sys);
    let cur: Vec<u64> = cpus
        .iter()
        .filter_map(|c| num(&c.join("cpufreq/scaling_cur_freq")))
        .collect();
    let first = cpus
        .iter()
        .map(|c| c.join("cpufreq"))
        .find(|d| d.join("scaling_max_freq").exists());
    let facts = (|| {
        let d = first?;
        Some(FreqFacts {
            cur_khz: u32::try_from(cur.iter().sum::<u64>().checked_div(cur.len() as u64)?).ok()?,
            max_khz: num(&d.join("scaling_max_freq"))?,
            cpuinfo_max_khz: num(&d.join("cpuinfo_max_freq"))?,
            governor: text(&d.join("scaling_governor"))?.trim().to_owned(),
            no_turbo: flag(&sys.join("devices/system/cpu/intel_pstate/no_turbo")),
            boost: flag(&sys.join("devices/system/cpu/cpufreq/boost")),
            epp: text(&d.join("energy_performance_preference")).map(|t| t.trim().to_owned()),
        })
    })();
    Avail::of(Source::Cpufreq, facts)
}
