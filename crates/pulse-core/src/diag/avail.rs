//! A source that cannot be read is data, not zero (FR-015): `Avail::Unavailable` names it.

use std::path::PathBuf;

/// What a reader could not get. The card lists these by name in one dim line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Source {
    Psi,
    CgroupPsi,
    Vmstat,
    Interrupts,
    Throttle,
    Cpufreq,
    Blocks,
    Gpu,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Avail<T> {
    Ok(T),
    Unavailable(Source),
}

impl<T> Avail<T> {
    pub fn of(source: Source, v: Option<T>) -> Self {
        v.map_or(Self::Unavailable(source), Self::Ok)
    }

    pub fn ok(&self) -> Option<&T> {
        match self {
            Self::Ok(v) => Some(v),
            Self::Unavailable(_) => None,
        }
    }

    pub fn missing(&self) -> Option<Source> {
        match self {
            Self::Ok(_) => None,
            Self::Unavailable(s) => Some(*s),
        }
    }
}

/// Injectable roots, as `SamplerConfig` has them, so fixtures stand in for the kernel.
#[derive(Debug, Clone)]
pub struct Roots {
    pub proc: PathBuf,
    pub sys: PathBuf,
    pub cgroup: PathBuf,
}

impl Roots {
    pub fn new(proc: impl Into<PathBuf>, sys: impl Into<PathBuf>) -> Self {
        let sys = sys.into();
        Self {
            proc: proc.into(),
            cgroup: sys.join("fs/cgroup"),
            sys,
        }
    }

    pub fn system() -> Self {
        Self::new("/proc", "/sys")
    }
}
