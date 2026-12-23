//! Calm plain-text output for `pulse status`, reusing `pulse-scene` formatters and wording.

use std::fmt::Write as _;

use pulse_core::snapshot::Snapshot;
use pulse_scene::format::{bytes, percent, rate};
use pulse_scene::why::why_model;

pub fn format(snap: &Snapshot) -> String {
    let mut out = String::new();
    let cores = snap.cpu.per_core.len();
    let _ = writeln!(out, "CPU: {} ({cores} cores)", percent(snap.cpu.total_pct));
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
    if let Some(n) = snap
        .nets
        .iter()
        .find(|n| n.up)
        .or_else(|| snap.nets.first())
    {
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
        let state = if b.charging { "charging" } else { "on battery" };
        let _ = writeln!(out, "Battery: {} ({state})", percent(b.pct));
    }
    if let Some(g) = &snap.gpu {
        let _ = writeln!(out, "GPU: {}", percent(g.util_pct));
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
