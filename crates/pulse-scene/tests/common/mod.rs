//! Shared builders for the CT-002 test files.
#![allow(dead_code)]

use pulse_core::{CpuSample, History, SeriesId, Snapshot};
use pulse_scene::geometry::{ChartGeometry, chart_geometry};
use pulse_scene::model::{ChartSpec, ScaleMode};
use pulse_scene::scale::ScaleState;

pub const CAP: usize = 300;

pub fn spec() -> ChartSpec {
    ChartSpec {
        series: SeriesId::CpuTotal,
        scale: ScaleMode::Fixed(0.0..100.0),
    }
}

/// Pushes one cycle per value; `None` records a suspend gap before that cycle.
pub fn history(cap: usize, values: &[Option<f32>]) -> History {
    let mut h = History::new(cap);
    for (i, v) in values.iter().enumerate() {
        let snap = Snapshot {
            seq: i as u64 + 1,
            cpu: CpuSample {
                total_pct: v.unwrap_or(0.0),
                per_core: Vec::new(),
                fresh: true,
            },
            ..Snapshot::default()
        };
        h.push_cycle(&snap, v.is_none());
    }
    h
}

pub fn some(v: &[f32]) -> Vec<Option<f32>> {
    v.iter().copied().map(Some).collect()
}

pub fn geo(h: &History, size: (f32, f32), phase: f32) -> ChartGeometry {
    chart_geometry(&spec(), h, size, phase, &mut ScaleState::default())
}
