//! Bounded descent of the cgroup tree to the unit holding the pressure (FR-006, FR-007).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::avail::{Avail, Roots, Source};
use super::read::{num, psi, text};
use super::rules::table;
use super::types::{CulpritProbe, Resource, SysPsi, TopProc};
use crate::procs::UnitPath;
use stat::parse_stat;

/// FR-006: pressure-file reads per diagnostic cycle, and tree depth.
pub const MAX_READS: usize = 40;
pub const MAX_DEPTH: usize = 6;
/// FR-007: members of a unit that are looked at.
pub const MAX_PIDS: usize = 32;

const fn file(r: Resource) -> &'static str {
    match r {
        Resource::Cpu => "cpu.pressure",
        Resource::Memory => "memory.pressure",
        Resource::Io => "io.pressure",
    }
}

#[derive(Default)]
pub struct Prober {
    /// Per-pid counters of the previous probe, for the tick and byte deltas.
    prev: HashMap<(Resource, u32), u64>,
    /// Pressure files read by the last `probe` (for the bound test and the cost spike).
    pub last_reads: usize,
}

struct Step {
    path: PathBuf,
    unit: UnitPath,
    some10: f32,
}

impl Prober {
    pub fn probe(&mut self, roots: &Roots, psi: &SysPsi) -> Avail<Vec<CulpritProbe>> {
        let mut budget = MAX_READS;
        let mut found = false;
        let mut attempted = false;
        let mut out = Vec::new();
        let mut next = HashMap::new();
        for (res, sys) in [
            (Resource::Memory, psi.memory.some.avg10),
            (Resource::Io, psi.io.some.avg10),
            (Resource::Cpu, psi.cpu.some.avg10),
        ] {
            if sys < table::entry(res) {
                continue;
            }
            attempted = true;
            let Some(step) = Self::descend(&roots.cgroup, res, sys, &mut budget, &mut found) else {
                continue;
            };
            let swap = (res == Resource::Memory)
                .then(|| num::<u64>(&step.path.join("memory.swap.current")))
                .flatten();
            let top = self.top(roots, &step.path, res, &mut next);
            out.push(CulpritProbe {
                resource: res,
                unit: step.unit,
                unit_some10: step.some10,
                unit_swap_bytes: swap,
                top,
            });
        }
        self.last_reads = MAX_READS - budget;
        self.prev = next;
        if attempted && !found {
            Avail::Unavailable(Source::CgroupPsi)
        } else {
            Avail::Ok(out)
        }
    }

    fn descend(
        cg: &Path,
        res: Resource,
        system: f32,
        budget: &mut usize,
        found: &mut bool,
    ) -> Option<Step> {
        let mut cur = Step {
            path: cg.to_owned(),
            unit: UnitPath::root(),
            some10: system,
        };
        for _ in 0..MAX_DEPTH {
            let mut kids: Vec<PathBuf> = fs::read_dir(&cur.path)
                .ok()?
                .flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.path())
                .collect();
            kids.sort();
            let mut best: Option<(f32, PathBuf)> = None;
            for k in kids {
                if *budget == 0 {
                    break;
                }
                *budget -= 1;
                let Some(p) = psi::read_pair(&k.join(file(res))) else {
                    continue;
                };
                *found = true;
                if best.as_ref().is_none_or(|b| p.some.avg10 > b.0) {
                    best = Some((p.some.avg10, k));
                }
            }
            let Some((v, path)) = best else { break };
            if v < cur.some10 * 0.5 || v < table::entry(res) {
                break;
            }
            let mut unit = cur.unit.0;
            unit.push(path.file_name()?.to_string_lossy().into_owned());
            cur = Step {
                path,
                unit: UnitPath(unit),
                some10: v,
            };
        }
        (cur.unit != UnitPath::root()).then_some(cur)
    }

    /// The member with the biggest CPU tick or io byte delta, or the biggest resident size.
    fn top(
        &self,
        roots: &Roots,
        unit: &Path,
        res: Resource,
        next: &mut HashMap<(Resource, u32), u64>,
    ) -> Option<TopProc> {
        let page = rustix::param::page_size() as f64;
        let pids: Vec<u32> = text(&unit.join("cgroup.procs"))?
            .lines()
            .filter_map(|l| l.trim().parse().ok())
            .take(MAX_PIDS)
            .collect();
        let mut best: Option<TopProc> = None;
        for pid in pids {
            let dir = roots.proc.join(pid.to_string());
            let Some((comm, ticks)) = text(&dir.join("stat")).and_then(|t| parse_stat(&t)) else {
                continue;
            };
            let counter = match res {
                Resource::Cpu => Some(ticks),
                Resource::Io => io_bytes(&dir),
                Resource::Memory => None,
            };
            let measure = match (res, counter) {
                (Resource::Memory, _) => resident(&dir).map(|p| p as f64 * page),
                (_, Some(now)) => {
                    next.insert((res, pid), now);
                    self.prev
                        .get(&(res, pid))
                        .map(|before| now.saturating_sub(*before) as f64)
                }
                _ => None,
            };
            if let Some(m) = measure.filter(|m| *m > 0.0)
                && best.as_ref().is_none_or(|b| m > b.measure)
            {
                best = Some(TopProc { comm, measure: m });
            }
        }
        best
    }
}

fn resident(dir: &Path) -> Option<u64> {
    text(&dir.join("statm"))?
        .split_ascii_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

fn io_bytes(dir: &Path) -> Option<u64> {
    let t = text(&dir.join("io"))?;
    let field = |k: &str| {
        t.lines()
            .find_map(|l| l.strip_prefix(k)?.trim().parse::<u64>().ok())
    };
    Some(field("read_bytes:")? + field("write_bytes:")?)
}

mod stat;

#[cfg(test)]
mod tests;
