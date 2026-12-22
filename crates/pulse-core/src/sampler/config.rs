//! `SamplerConfig` and its validation (CT-001: interval 0.5..5 s, history 1..=3600).

use std::path::PathBuf;
use std::time::Duration;

/// The shortest time between two process scans while the panel is open.
const PROCESS_FLOOR: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq)]
pub struct SamplerConfig {
    pub interval: Duration,
    pub history_cap: usize,
    pub procfs_root: PathBuf,
    pub sysfs_root: PathBuf,
}

impl Default for SamplerConfig {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(1),
            history_cap: 300,
            procfs_root: "/proc".into(),
            sysfs_root: "/sys".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SamplerError {
    BadInterval,
    BadCap,
}

impl std::fmt::Display for SamplerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::BadInterval => "interval must be between 0.5 and 5 seconds",
            Self::BadCap => "history size must be between 1 and 3600 samples",
        })
    }
}

impl std::error::Error for SamplerError {}

impl SamplerConfig {
    pub fn validate(&self) -> Result<(), SamplerError> {
        if !(Duration::from_millis(500)..=Duration::from_secs(5)).contains(&self.interval) {
            return Err(SamplerError::BadInterval);
        }
        if !(1..=3600).contains(&self.history_cap) {
            return Err(SamplerError::BadCap);
        }
        Ok(())
    }
}

impl SamplerConfig {
    /// Cycles between two process scans while the panel is open: `ceil(2 s / interval)`, so the
    /// scan is never faster than 2 s and follows the interval when that is longer (CT-001 1.4).
    pub fn process_every(&self) -> u32 {
        let micros = self.interval.as_micros().max(1);
        PROCESS_FLOOR.as_micros().div_ceil(micros).max(1) as u32
    }

    pub fn process_period(&self) -> Duration {
        self.interval * self.process_every()
    }
}
