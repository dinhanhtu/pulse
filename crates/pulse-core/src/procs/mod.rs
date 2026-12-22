//! Process model: entries, the cgroup unit tree and the scanner that fills them.

pub mod cache;
pub mod cgroup;
pub mod filter;
pub mod scan;
pub mod tree;
pub mod users;

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessEntry {
    pub pid: u32,
    /// Process start time in clock ticks since boot: with `pid` it is the identity (BL-005).
    pub start_ticks: u64,
    pub name: String,
    pub cmdline: String,
    pub uid: u32,
    pub state: char,
    /// Percent of one core.
    pub cpu_pct: f32,
    pub rss: u64,
    pub nice: i32,
    pub unit: UnitPath,
}

/// Components of a cgroup path, leading empty component included: `/a/b` is `["", "a", "b"]`
/// and the root is `[""]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitPath(pub Vec<String>);

impl UnitPath {
    pub fn root() -> Self {
        Self(vec![String::new()])
    }

    pub fn parse(path: &str) -> Self {
        let trimmed = path.trim_end_matches('/');
        if trimmed.is_empty() {
            return Self::root();
        }
        Self(trimmed.split('/').map(str::to_owned).collect())
    }

    /// Display name: the last path component (plan: unit display name).
    pub fn name(&self) -> &str {
        match self.0.last().map(String::as_str) {
            Some("") | None => "/",
            Some(s) => s,
        }
    }

    pub fn starts_with(&self, prefix: &UnitPath) -> bool {
        self.0.starts_with(&prefix.0)
    }
}

impl fmt::Display for UnitPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.len() <= 1 {
            return f.write_str("/");
        }
        f.write_str(&self.0.join("/"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TotalsFrom {
    Cgroup,
    ProcSum,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnitNode {
    pub path: UnitPath,
    pub children: Vec<UnitNode>,
    /// Pids that belong directly to this unit, not to a child.
    pub pids: Vec<u32>,
    pub cpu_pct: f32,
    pub mem: u64,
    pub nprocs: u32,
    pub totals_from: TotalsFrom,
}

impl UnitNode {
    pub fn new(path: UnitPath) -> Self {
        Self {
            path,
            children: Vec::new(),
            pids: Vec::new(),
            cpu_pct: 0.0,
            mem: 0,
            nprocs: 0,
            totals_from: TotalsFrom::ProcSum,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcTable {
    pub entries: Vec<ProcessEntry>,
    pub tree: UnitNode,
    pub cgroup_v2: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_path_round_trips_and_names_the_last_component() {
        let p = UnitPath::parse("/system.slice/sshd.service");
        assert_eq!(p.0, ["", "system.slice", "sshd.service"]);
        assert_eq!(p.to_string(), "/system.slice/sshd.service");
        assert_eq!(p.name(), "sshd.service");
        assert_eq!(UnitPath::parse("/"), UnitPath::root());
        assert_eq!(UnitPath::root().name(), "/");
        assert!(p.starts_with(&UnitPath::parse("/system.slice")));
    }
}
