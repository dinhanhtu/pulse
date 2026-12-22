//! History: every series the snapshots carry, created lazily (data-model.md).

use std::collections::HashMap;

use crate::snapshot::Snapshot;

pub use series::{Entry, Series};

mod series;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SeriesId {
    CpuTotal,
    CpuCore(u16),
    /// Percent of total memory in use.
    MemUsed,
    /// Percent of swap in use.
    SwapUsed,
    NetRx(String),
    NetTx(String),
    DiskRead(String),
    DiskWrite(String),
    Temp(String),
    BatteryPct,
    GpuUtil,
}

static EMPTY: Series<f32> = Series::empty();

/// All series, created the first time a snapshot carries them.
#[derive(Debug, Clone)]
pub struct History {
    cap: usize,
    map: HashMap<SeriesId, Series<f32>>,
}

impl History {
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            map: HashMap::new(),
        }
    }

    pub fn cap(&self) -> usize {
        self.cap
    }

    /// An unknown id reads as an empty series rather than an error (CT-001).
    pub fn series(&self, id: &SeriesId) -> &Series<f32> {
        self.map.get(id).unwrap_or(&EMPTY)
    }

    pub fn ids(&self) -> impl Iterator<Item = &SeriesId> {
        self.map.keys()
    }

    /// Records one cycle. `gap` first writes a gap entry to every series so a suspend or long
    /// pause breaks the line instead of being interpolated across.
    pub fn push_cycle(&mut self, snap: &Snapshot, gap: bool) {
        if gap {
            for s in self.map.values_mut() {
                s.push(snap.seq.saturating_sub(1), snap.at, None);
            }
        }
        for (id, v) in cycle_values(snap) {
            let cap = self.cap;
            self.map
                .entry(id)
                .or_insert_with(|| Series::new(cap))
                .push(snap.seq, snap.at, v);
        }
        // A series the snapshot no longer carries (unplugged interface) records a gap and is
        // dropped once a whole window of it is empty.
        for s in self.map.values_mut() {
            if s.last().is_none_or(|e| e.seq != snap.seq) {
                s.push(snap.seq, snap.at, None);
            }
        }
        self.map.retain(|_, s| s.has_value());
    }
}

fn cycle_values(snap: &Snapshot) -> Vec<(SeriesId, Option<f32>)> {
    let mut v = Vec::with_capacity(16 + snap.cpu.per_core.len());
    let fresh = |ok: bool, x: f32| ok.then_some(x);
    v.push((
        SeriesId::CpuTotal,
        fresh(snap.cpu.fresh, snap.cpu.total_pct),
    ));
    for (i, c) in snap.cpu.per_core.iter().enumerate() {
        v.push((SeriesId::CpuCore(i as u16), fresh(snap.cpu.fresh, c.pct)));
    }
    let pct = |used: u64, total: u64| (total > 0).then(|| used as f32 * 100.0 / total as f32);
    v.push((SeriesId::MemUsed, pct(snap.mem.used, snap.mem.total)));
    v.push((
        SeriesId::SwapUsed,
        pct(snap.mem.swap_used, snap.mem.swap_total),
    ));
    for d in &snap.disks {
        v.push((
            SeriesId::DiskRead(d.dev.clone()),
            fresh(d.fresh, d.read_bps as f32),
        ));
        v.push((
            SeriesId::DiskWrite(d.dev.clone()),
            fresh(d.fresh, d.write_bps as f32),
        ));
    }
    for n in &snap.nets {
        v.push((
            SeriesId::NetRx(n.iface.clone()),
            fresh(n.fresh, n.rx_bps as f32),
        ));
        v.push((
            SeriesId::NetTx(n.iface.clone()),
            fresh(n.fresh, n.tx_bps as f32),
        ));
    }
    for t in &snap.temps {
        v.push((SeriesId::Temp(t.label.clone()), Some(t.celsius)));
    }
    if let Some(b) = &snap.battery {
        v.push((SeriesId::BatteryPct, Some(b.pct)));
    }
    if let Some(g) = &snap.gpu {
        v.push((SeriesId::GpuUtil, Some(g.util_pct)));
    }
    v
}
