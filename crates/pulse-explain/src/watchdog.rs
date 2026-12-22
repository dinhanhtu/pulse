//! Waits for the child, and kills it on timeout or on breaching the soft memory cap (FR-037).

use std::io;
use std::time::{Duration, Instant};

use crate::spawn::{ExitKind, Running};

#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub deadline: Duration,
    /// How often the exit is polled.
    pub poll: Duration,
    /// How often `VmRSS` is read; slower than the exit poll because it opens a file.
    pub rss_every: Duration,
}

impl Timing {
    pub fn standard(timeout_secs: u32) -> Self {
        Self {
            deadline: Duration::from_secs(u64::from(timeout_secs)),
            poll: Duration::from_millis(50),
            rss_every: Duration::from_millis(200),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Exited(ExitKind),
    /// Killed and reaped.
    TimedOut,
    /// Killed and reaped; the figure is the resident memory that breached the cap.
    MemoryBreach {
        rss_mib: u64,
    },
}

pub fn watch(child: &mut dyn Running, t: &Timing, cap_mib: u64) -> io::Result<Verdict> {
    let start = Instant::now();
    let mut next_rss = start;
    loop {
        if let Some(exit) = child.try_wait()? {
            return Ok(Verdict::Exited(exit));
        }
        let now = Instant::now();
        if now.duration_since(start) >= t.deadline {
            child.kill();
            return Ok(Verdict::TimedOut);
        }
        if now >= next_rss {
            next_rss = now + t.rss_every;
            if let Some(rss_mib) = child.rss_mib().filter(|r| *r > cap_mib) {
                child.kill();
                return Ok(Verdict::MemoryBreach { rss_mib });
            }
        }
        std::thread::sleep(t.poll);
    }
}

#[cfg(test)]
mod tests;
