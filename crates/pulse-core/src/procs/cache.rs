//! Fields that never change for a process, read once per `(pid, start_ticks)` (BL-008).
//! The start time is part of the key so a recycled pid is never given the old name.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use super::UnitPath;

#[derive(Debug, Clone)]
pub struct Static {
    pub name: String,
    pub cmdline: String,
    pub uid: u32,
    pub unit: UnitPath,
}

#[derive(Default)]
pub struct StaticCache {
    map: HashMap<(u32, u64), Static>,
}

impl StaticCache {
    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// `comm` comes from the stat line the caller already has, so no extra read for the name.
    pub fn get(&mut self, proc_root: &Path, pid: u32, start: u64, comm: &str) -> &Static {
        self.map
            .entry((pid, start))
            .or_insert_with(|| load(&proc_root.join(pid.to_string()), comm))
    }

    /// Drop entries of processes that are gone so the cache cannot grow without bound.
    pub fn retain_alive(&mut self, alive: &HashSet<(u32, u64)>) {
        self.map.retain(|k, _| alive.contains(k));
    }
}

fn load(dir: &Path, comm: &str) -> Static {
    let cmdline = fs::read(dir.join("cmdline"))
        .map(|b| {
            String::from_utf8_lossy(&b)
                .split('\0')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    let uid = fs::read_to_string(dir.join("status"))
        .ok()
        .and_then(|s| {
            s.lines().find_map(|l| {
                l.strip_prefix("Uid:")?
                    .split_ascii_whitespace()
                    .next()?
                    .parse()
                    .ok()
            })
        })
        .unwrap_or(0);
    Static {
        name: comm.to_owned(),
        // Zombies and kernel threads have an empty cmdline: show the name instead of nothing.
        cmdline: if cmdline.is_empty() {
            format!("[{comm}]")
        } else {
            cmdline
        },
        uid,
        unit: unit_of(dir),
    }
}

/// The unified (`0::`) line of `/proc/<pid>/cgroup`. On a v1-only host there is none, so every
/// process lands in the root unit and the front end shows the flat list (TC-018).
pub fn unit_of(dir: &Path) -> UnitPath {
    fs::read_to_string(dir.join("cgroup"))
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("0::").map(UnitPath::parse))
        })
        .unwrap_or_else(UnitPath::root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_process_gets_uid_unit_and_a_bracketed_cmdline() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/proc");
        let mut c = StaticCache::default();
        let s = c.get(&root, 1, 16, "systemd");
        assert_eq!(
            (s.uid, s.unit.to_string(), s.cmdline.as_str()),
            (0, "/init.scope".into(), "[systemd]")
        );
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn same_pid_with_a_new_start_time_is_a_different_process() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/proc");
        let mut c = StaticCache::default();
        c.get(&root, 1, 16, "old");
        assert_eq!(c.get(&root, 1, 99, "new").name, "new");
        c.retain_alive(&HashSet::from([(1, 99)]));
        assert_eq!(c.len(), 1);
    }
}
