//! `Diagnoser::push`: a pure function of the samples it was given (FR-016). No I/O, no clock; time
//! is only the difference between the samples' own monotonic stamps.

use std::sync::Arc;

use super::avail::Source;
use super::finding::{CalmFacts, Diagnosis, Evidence, Finding, FindingKind};
use super::hysteresis::{Adopt, Track};
use super::rank::rank;
use super::rules::{self, Window};
use super::types::{DiagSample, Drivers};

/// Sources without which "nothing is wrong" would be a guess. No GPU is not a failure, and the
/// cgroup files only name who is responsible.
const NEEDED: [Source; 6] = [
    Source::Psi,
    Source::Vmstat,
    Source::Interrupts,
    Source::Throttle,
    Source::Cpufreq,
    Source::Blocks,
];

#[derive(Default)]
struct Slot {
    track: Track,
    adopt: Adopt,
    evidence: Vec<Evidence>,
}

pub struct Diagnoser {
    window: Window,
    slots: Vec<(FindingKind, Slot)>,
    samples: u32,
    drivers: Option<Arc<Drivers>>,
}

impl Default for Diagnoser {
    fn default() -> Self {
        Self {
            window: Window::default(),
            slots: FindingKind::ALL
                .iter()
                .map(|k| (*k, Slot::default()))
                .collect(),
            samples: 0,
            drivers: None,
        }
    }
}

fn unavailable(s: &DiagSample) -> Vec<Source> {
    [
        s.psi.missing(),
        s.vm.missing(),
        s.irq.missing(),
        s.throttle.missing(),
        s.freq.missing(),
        s.blocks.missing(),
        s.gpu.missing(),
        s.culprits.missing(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

impl Diagnoser {
    /// Back to the warm-up state: a fold must not leave old findings or old drivers behind (FR-021).
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn set_drivers(&mut self, d: Arc<Drivers>) {
        self.drivers = Some(d);
    }

    pub fn push(&mut self, sample: DiagSample) -> Diagnosis {
        self.samples += 1;
        let missing = unavailable(&sample);
        self.window.push(sample);
        let mut out = Diagnosis {
            samples: self.samples,
            unavailable: missing,
            step_secs: self.window.secs(),
            drivers: self.drivers.clone(),
            ..Diagnosis::default()
        };
        if !self.window.has_pair() {
            return out;
        }
        out.ready = true;
        for (kind, raw) in rules::evaluate(&self.window) {
            let Some((_, slot)) = self.slots.iter_mut().find(|(k, _)| *k == kind) else {
                continue;
            };
            let was = slot.track.is_active();
            let Some(active) = slot.track.step(raw.level, raw.below_clear, self.samples) else {
                slot.adopt.reset();
                slot.evidence.clear();
                continue;
            };
            if !raw.evidence.is_empty() {
                slot.evidence = raw.evidence;
            }
            if was {
                slot.adopt.step(raw.culprit);
            } else {
                slot.adopt.seed(raw.culprit);
            }
            let named = slot.adopt.current();
            out.findings.push(Finding {
                kind,
                severity: active.severity,
                evidence: slot.evidence.clone(),
                unit: named.map(|c| c.0.clone()),
                process: named.and_then(|c| c.1.clone()),
                raised_at_sample: active.raised_at,
            });
        }
        rank(&mut out.findings);
        out.calm = self.calm(&out);
        out
    }

    fn calm(&self, d: &Diagnosis) -> Option<CalmFacts> {
        let blocked = d.unavailable.iter().any(|s| NEEDED.contains(s));
        if !d.ready || !d.findings.is_empty() || blocked {
            return None;
        }
        let p = self.window.cur()?.psi.ok()?;
        Some(CalmFacts {
            cpu_some10: p.cpu.some.avg10,
            memory_some10: p.memory.some.avg10,
            io_some10: p.io.some.avg10,
        })
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_edge;
