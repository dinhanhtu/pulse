//! Calm plain-text output for `pulse status`, reusing `pulse-scene` formatters and wording.

use std::fmt::Write as _;

use pulse_core::snapshot::Snapshot;
use pulse_scene::format::{bytes, percent, rate};
use pulse_scene::why::why_model;

pub fn format(snap: &Snapshot) -> String {
    let mut out = String::new();
    let cores = snap.cpu.per_core.len();
    let freqs: Vec<u64> = snap
        .cpu
        .per_core
        .iter()
        .filter_map(|c| c.freq_khz.map(u64::from))
        .collect();
    let clock = if freqs.is_empty() {
        String::new()
    } else {
        let avg = freqs.iter().sum::<u64>() as f64 / freqs.len() as f64 / 1e6;
        format!(", {avg:.1} GHz avg")
    };
    let _ = writeln!(
        out,
        "CPU: {} ({cores} cores{clock})",
        percent(snap.cpu.total_pct)
    );
    let _ = writeln!(
        out,
        "Memory: {} / {}",
        bytes(snap.mem.used),
        bytes(snap.mem.total)
    );
    if let Some(d) = snap.disks.first() {
        let _ = writeln!(
            out,
            "Disk ({}): read {}  write {}",
            d.dev,
            rate(d.read_bps),
            rate(d.write_bps)
        );
    }
    let net = snap
        .nets
        .iter()
        .filter(|n| n.up && n.iface != "lo")
        .max_by(|a, b| (a.rx_bps + a.tx_bps).total_cmp(&(b.rx_bps + b.tx_bps)))
        .or_else(|| snap.nets.iter().find(|n| n.up))
        .or_else(|| snap.nets.first());
    if let Some(n) = net {
        let _ = writeln!(
            out,
            "Network ({}): down {}  up {}",
            n.iface,
            rate(n.rx_bps),
            rate(n.tx_bps)
        );
    }
    if let Some(t) = snap.temps.first() {
        let _ = writeln!(out, "Temperature ({}): {:.0}°C", t.label, t.celsius);
    }
    if let Some(b) = &snap.battery {
        let mut parts = vec![if b.charging { "charging" } else { "on battery" }.to_owned()];
        if let Some(w) = b.watts {
            parts.push(format!("{w:.1} W"));
        }
        if let Some(h) = b.health_pct {
            parts.push(format!("health {}", percent(h)));
        }
        if let Some(c) = b.cycles {
            parts.push(format!("{c} cycles"));
        }
        let _ = writeln!(out, "Battery: {} ({})", percent(b.pct), parts.join(", "));
    }
    if let Some(g) = &snap.gpu {
        let mut extra = Vec::new();
        if let (Some(u), Some(t)) = (g.vram_used, g.vram_total) {
            extra.push(format!("VRAM {} / {}", bytes(u), bytes(t)));
        }
        if let Some(cur) = g.cur_mhz {
            extra.push(match g.max_mhz {
                Some(max) => format!("{cur}/{max} MHz"),
                None => format!("{cur} MHz"),
            });
        }
        let suffix = if extra.is_empty() {
            String::new()
        } else {
            format!(" ({})", extra.join(", "))
        };
        let _ = writeln!(out, "GPU: {}{suffix}", percent(g.util_pct));
    }
    if let Some(diag) = &snap.diag {
        let model = why_model(diag);
        let _ = writeln!(out, "Why slow?: {}", model.headline);
        for row in &model.rows {
            let _ = writeln!(out, "  [{}] {}: {}", row.word, row.title, row.sentence);
            for ev in &row.evidence {
                let _ = writeln!(out, "    {ev}");
            }
            if let Some(who) = &row.who {
                let _ = writeln!(out, "    {who}");
            }
        }
        if let Some(unavail) = &model.unavailable_line {
            let _ = writeln!(out, "  {unavail}");
        }
    }
    out.trim_end().to_owned()
}
