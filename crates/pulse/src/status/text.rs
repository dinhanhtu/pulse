//! Calm plain-text output for `pulse status`, reusing `pulse-scene` formatters and wording.

use std::fmt::Write as _;

use pulse_core::snapshot::Snapshot;
use pulse_core::sysinfo::SystemInfo;
use pulse_scene::format::{bytes, percent, rate};
use pulse_scene::why::why_model;

pub fn format(snap: &Snapshot, info: &SystemInfo) -> String {
    let mut out = String::new();
    let hw: Vec<&str> = [
        info.manufacturer.as_deref(),
        info.product_name.as_deref(),
        info.os_name.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !hw.is_empty() {
        let _ = writeln!(out, "System: {}", hw.join(" · "));
    }
    if let Some(k) = &info.kernel {
        let _ = writeln!(out, "Kernel: {k}");
    }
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
    let model = info
        .cpu_model
        .as_deref()
        .map_or(String::new(), |m| format!(" — {m}"));
    let _ = writeln!(
        out,
        "CPU: {} ({cores} cores{clock}){model}",
        percent(snap.cpu.total_pct)
    );
    let _ = writeln!(
        out,
        "Memory: {} / {}",
        bytes(snap.mem.used),
        bytes(snap.mem.total)
    );
    if let Some(d) = snap.disks.first() {
        let meta = info
            .disks
            .iter()
            .find(|di| di.dev == d.dev)
            .map(|di| match &di.model {
                Some(m) => format!(", {m} ({})", di.kind),
                None => format!(", {}", di.kind),
            })
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "Disk ({}{meta}): read {}  write {}",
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
        let mac = info
            .links
            .iter()
            .find(|l| l.iface == n.iface)
            .and_then(|l| l.mac.as_deref())
            .map_or(String::new(), |m| format!(", {m}"));
        let _ = writeln!(
            out,
            "Network ({}{mac}): down {}  up {}",
            n.iface,
            rate(n.rx_bps),
            rate(n.tx_bps)
        );
    }
    if let Some(wl) = info.wireless.first() {
        let sig = wl
            .signal_dbm
            .map_or(String::new(), |d| format!("{d:.0} dBm"));
        let qual = wl
            .link_quality
            .map_or(String::new(), |q| format!("quality {q:.0}"));
        let parts: Vec<&str> = [sig.as_str(), qual.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        if !parts.is_empty() {
            let _ = writeln!(out, "Wi-Fi ({}): {}", wl.iface, parts.join(", "));
        }
    }
    let vpns: Vec<&str> = info
        .links
        .iter()
        .filter(|l| l.vpn && l.up)
        .map(|l| l.iface.as_str())
        .collect();
    if !vpns.is_empty() {
        let _ = writeln!(out, "VPN: {} (up)", vpns.join(", "));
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
