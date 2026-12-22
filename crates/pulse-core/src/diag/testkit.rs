//! In-memory samples for the engine and rule tests: a calm host, changed field by field.

use std::time::{Duration, Instant};

use super::avail::{Avail, Source};
use super::types::*;
use crate::procs::UnitPath;

/// Seconds between two samples in a test series (the default 5 s interval would be 5).
pub const STEP: u64 = 5;

pub struct Clock(Instant);

impl Clock {
    pub fn new() -> Self {
        Self(Instant::now())
    }

    /// Sample number `i`: calm, counters at zero, `STEP` seconds after number `i - 1`.
    pub fn calm(&self, i: u32) -> DiagSample {
        DiagSample {
            at: self.0 + Duration::from_secs(STEP * u64::from(i)),
            psi: Avail::Ok(SysPsi::default()),
            vm: Avail::Ok(VmCounters::default()),
            irq: Avail::Ok(IrqCounters::default()),
            throttle: Avail::Ok(Throttle::default()),
            freq: Avail::Ok(FreqFacts {
                cur_khz: 2_000_000,
                max_khz: 3_000_000,
                cpuinfo_max_khz: 3_000_000,
                governor: "schedutil".into(),
                no_turbo: Some(false),
                boost: Some(true),
                epp: None,
            }),
            blocks: Avail::Ok(vec![BlockStat {
                dev: "blk0".into(),
                class: DeviceClass::Sata,
                ios: 0,
                ticks_ms: 0,
                io_ticks_ms: 0,
                in_flight: 0,
                nr_requests: 64,
            }]),
            gpu: Avail::Unavailable(Source::Gpu),
            culprits: Avail::Ok(Vec::new()),
            cpu_busy_pct: None,
        }
    }

    /// `n` samples, each shaped by `f(index, &mut sample)`.
    pub fn series(&self, n: u32, f: impl Fn(u32, &mut DiagSample)) -> Vec<DiagSample> {
        (0..n)
            .map(|i| {
                let mut s = self.calm(i);
                f(i, &mut s);
                s
            })
            .collect()
    }
}

pub fn psi(some: f32, full: Option<f32>) -> PsiPair {
    let line = |a: f32| PsiLine {
        avg10: a,
        total_us: 0,
    };
    PsiPair {
        some: line(some),
        full: full.map(line),
    }
}

/// A counter that gains `per_s` every second at the series' step.
pub fn count(i: u32, per_s: f32) -> u64 {
    (per_s * (STEP as f32) * i as f32) as u64
}

pub fn unit(path: &str) -> UnitPath {
    UnitPath::parse(path)
}

pub fn probe(r: Resource, path: &str, comm: &str) -> CulpritProbe {
    CulpritProbe {
        resource: r,
        unit: unit(path),
        unit_some10: 40.0,
        unit_swap_bytes: None,
        top: Some(TopProc {
            comm: comm.into(),
            measure: 1.0,
        }),
    }
}
