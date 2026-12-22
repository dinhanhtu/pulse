//! Per-cycle process scan: one `/proc/<pid>/stat` read per process, everything static cached.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

use super::ProcessEntry;
use super::cache::StaticCache;
use crate::clock::Now;

mod read;

const PF_KTHREAD: u64 = 0x0020_0000;

struct Stat<'a> {
    comm: &'a str,
    state: char,
    flags: u64,
    ticks: u64,
    nice: i32,
    start: u64,
    rss_pages: u64,
}

/// The command name sits in parentheses and may itself contain spaces and parentheses, so the
/// numeric fields are located from the last `)`.
fn parse_stat(s: &str) -> Option<Stat<'_>> {
    let open = s.find('(')?;
    let close = s.rfind(')')?;
    let mut f = [""; 22];
    for (slot, v) in f
        .iter_mut()
        .zip(s.get(close + 2..)?.split_ascii_whitespace())
    {
        *slot = v;
    }
    let n = |i: usize| f[i].parse::<u64>().ok();
    Some(Stat {
        comm: &s[open + 1..close],
        state: f[0].chars().next()?,
        flags: n(6)?,
        ticks: n(11)? + n(12)?,
        nice: f[16].parse().ok()?,
        start: n(19)?,
        rss_pages: n(21)?,
    })
}

/// `(start_ticks, nice)` of one process, read fresh: the identity check of the action API.
pub fn identity(proc_root: &Path, pid: u32) -> Option<(u64, i32)> {
    let text = fs::read_to_string(proc_root.join(pid.to_string()).join("stat")).ok()?;
    let s = parse_stat(&text)?;
    Some((s.start, s.nice))
}

pub struct Scanner {
    cache: StaticCache,
    prev: HashMap<u32, (u64, u64, Instant)>,
    hz: f64,
    page: u64,
    scans: u64,
    buf: Vec<u8>,
}

impl Default for Scanner {
    fn default() -> Self {
        Self::with_units(
            rustix::param::clock_ticks_per_second(),
            rustix::param::page_size() as u64,
        )
    }
}

impl Scanner {
    /// Clock ticks per second and page size are injectable so fixtures do not depend on the host.
    pub fn with_units(hz: u64, page: u64) -> Self {
        Self {
            cache: StaticCache::default(),
            prev: HashMap::new(),
            hz: hz as f64,
            page,
            scans: 0,
            buf: Vec::new(),
        }
    }

    /// Rates need two consecutive scans; after a pause the old counters would produce spikes.
    pub fn forget_rates(&mut self) {
        self.prev.clear();
    }

    /// Number of scans performed: the lazy-scan test (TC-009) asserts it stays at zero.
    pub fn scans(&self) -> u64 {
        self.scans
    }

    pub fn cached(&self) -> usize {
        self.cache.len()
    }

    /// Each process is stamped when its own `stat` is read: a scan takes 10-70 ms and the
    /// position of a process within it changes between cycles.
    /// Kernel threads are left out to match `systemd-cgls`. A process that vanishes or is
    /// unreadable (hidepid) between listing and reading is skipped, never an error (EC3).
    pub fn scan(&mut self, proc_root: &Path, clock: Now) -> Vec<ProcessEntry> {
        self.scans += 1;
        let Some(mut dir) = read::ProcDir::open(proc_root) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut alive = HashSet::new();
        let mut now = HashMap::new();
        for pid in dir.pids() {
            let Some(n) = dir.read_stat(pid, &mut self.buf) else {
                continue;
            };
            let at = clock();
            let text = String::from_utf8_lossy(&self.buf[..n]);
            let Some(st) = parse_stat(&text) else {
                continue;
            };
            if st.flags & PF_KTHREAD != 0 {
                continue;
            }
            let cpu_pct = match self.prev.get(&pid) {
                Some((start, before, t)) if *start == st.start && at > *t => {
                    let secs = (at - *t).as_secs_f64();
                    (st.ticks.saturating_sub(*before) as f64 / self.hz / secs * 100.0) as f32
                }
                _ => 0.0,
            };
            let s = self.cache.get(proc_root, pid, st.start, st.comm).clone();
            alive.insert((pid, st.start));
            now.insert(pid, (st.start, st.ticks, at));
            out.push(ProcessEntry {
                pid,
                start_ticks: st.start,
                name: s.name,
                cmdline: s.cmdline,
                uid: s.uid,
                state: st.state,
                cpu_pct,
                rss: st.rss_pages * self.page,
                nice: st.nice,
                unit: s.unit,
            });
        }
        self.cache.retain_alive(&alive);
        self.prev = now;
        out.sort_by_key(|p| p.pid);
        out
    }
}

#[cfg(test)]
mod tests;
