//! Rows shown inside an expanded card: per core, per filesystem and device, per interface,
//! per sensor. Built only for expanded cards.

use pulse_core::{History, SeriesId, Snapshot};

use crate::format::{bytes, percent, rate, temp};
use crate::model::{ChartSpec, DetailRow, ScaleMode};

pub(crate) fn percent_chart(hist: &History, id: SeriesId) -> Option<ChartSpec> {
    chart(hist, id, ScaleMode::Fixed(0.0..100.0))
}

pub(crate) fn rate_chart(hist: &History, id: SeriesId) -> Option<ChartSpec> {
    chart(hist, id, ScaleMode::AutoRate)
}

/// A series that has never held a value has nothing to draw.
fn chart(hist: &History, series: SeriesId, scale: ScaleMode) -> Option<ChartSpec> {
    hist.series(&series)
        .has_value()
        .then_some(ChartSpec { series, scale })
}

fn row(label: impl Into<String>, value: String, chart: Option<ChartSpec>) -> DetailRow {
    DetailRow {
        label: label.into(),
        value,
        chart,
        tone: None,
    }
}

pub(crate) fn cpu(s: &Snapshot, h: &History) -> Vec<DetailRow> {
    let freq =
        |khz: Option<u32>| khz.map_or(String::new(), |k| format!("  {:.1} GHz", k as f32 / 1e6));
    let mut rows = Vec::with_capacity(s.cpu.per_core.len() + 1);
    let freqs: Vec<u64> = s
        .cpu
        .per_core
        .iter()
        .filter_map(|c| c.freq_khz.map(u64::from))
        .collect();
    if !freqs.is_empty() {
        let avg = freqs.iter().sum::<u64>() as f64 / freqs.len() as f64 / 1e6;
        rows.push(row("Average clock", format!("{avg:.1} GHz"), None));
    }
    rows.extend(s.cpu.per_core.iter().enumerate().map(|(i, c)| {
        let value = format!("{}{}", percent(c.pct), freq(c.freq_khz));
        row(
            format!("Core {i}"),
            value,
            percent_chart(h, SeriesId::CpuCore(i as u16)),
        )
    }));
    rows
}

pub(crate) fn memory(s: &Snapshot, h: &History) -> Vec<DetailRow> {
    let m = &s.mem;
    let mut rows = vec![
        row("Available", bytes(m.available), None),
        row("Cached", bytes(m.cached), None),
        row("Buffers", bytes(m.buffers), None),
    ];
    if m.swap_total > 0 {
        let v = format!("{} of {}", bytes(m.swap_used), bytes(m.swap_total));
        rows.push(row("Swap", v, percent_chart(h, SeriesId::SwapUsed)));
    }
    rows
}

pub(crate) fn disk(s: &Snapshot, h: &History) -> Vec<DetailRow> {
    let fs = s.fs.iter().map(|f| {
        let pct = if f.total > 0 {
            f.used as f32 * 100.0 / f.total as f32
        } else {
            0.0
        };
        let v = format!("{} of {} ({})", bytes(f.used), bytes(f.total), percent(pct));
        row(f.mount.clone(), v, None)
    });
    let devs = s.disks.iter().map(|d| {
        let v = format!("read {}  write {}", rate(d.read_bps), rate(d.write_bps));
        row(
            d.dev.clone(),
            v,
            rate_chart(h, SeriesId::DiskRead(d.dev.clone())),
        )
    });
    fs.chain(devs).collect()
}

pub(crate) fn network(s: &Snapshot, h: &History) -> Vec<DetailRow> {
    s.nets
        .iter()
        .map(|n| {
            let label = if n.up {
                n.iface.clone()
            } else {
                format!("{} (down)", n.iface)
            };
            let v = format!("\u{2193} {}  \u{2191} {}", rate(n.rx_bps), rate(n.tx_bps));
            row(label, v, rate_chart(h, SeriesId::NetRx(n.iface.clone())))
        })
        .collect()
}

pub(crate) fn temperature(s: &Snapshot, h: &History) -> Vec<DetailRow> {
    s.temps
        .iter()
        .map(|t| {
            row(
                t.label.clone(),
                temp(t.celsius),
                percent_chart(h, SeriesId::Temp(t.label.clone())),
            )
        })
        .collect()
}

pub(crate) fn battery(s: &Snapshot, h: &History) -> Vec<DetailRow> {
    let Some(b) = s.battery.as_ref() else {
        return Vec::new();
    };
    let mut rows = vec![
        row(
            "Charge",
            percent(b.pct),
            percent_chart(h, SeriesId::BatteryPct),
        ),
        row(
            "State",
            if b.charging { "Charging" } else { "On battery" }.to_owned(),
            None,
        ),
    ];
    if let Some(w) = b.watts {
        rows.push(row("Power", format!("{w:.1} W"), None));
    }
    if let Some(m) = b.eta_min {
        rows.push(row(
            "Remaining",
            format!("{}h {:02}m", m / 60, m % 60),
            None,
        ));
    }
    if let Some(hp) = b.health_pct {
        rows.push(row("Health", percent(hp), None));
    }
    if let Some(c) = b.cycles {
        rows.push(row("Cycles", format!("{c}"), None));
    }
    rows
}

pub(crate) fn gpu(s: &Snapshot, h: &History) -> Vec<DetailRow> {
    let Some(g) = s.gpu.as_ref() else {
        return Vec::new();
    };
    let mut rows = vec![row(
        "Utilisation",
        percent(g.util_pct),
        percent_chart(h, SeriesId::GpuUtil),
    )];
    if let (Some(used), Some(total)) = (g.vram_used, g.vram_total) {
        rows.push(row(
            "VRAM",
            format!("{} of {}", bytes(used), bytes(total)),
            None,
        ));
    }
    if let Some(cur) = g.cur_mhz {
        let v = match g.max_mhz {
            Some(max) => format!("{cur} / {max} MHz"),
            None => format!("{cur} MHz"),
        };
        rows.push(row("Clock", v, None));
    }
    rows
}
