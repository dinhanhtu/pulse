//! The card list (CT-002): which cards exist, what they say and which chart each one draws.
//! A resource the host does not expose produces no card at all (TC-002).

use pulse_core::fold::{CardId, FoldState};
use pulse_core::theme::Token;
use pulse_core::{History, SeriesId, Snapshot};

use crate::detail::{self, percent_chart, rate_chart};
use crate::format::{bytes, percent, rate};
use crate::model::CardModel;

mod sensors;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_sensors;
#[cfg(test)]
mod tests_why;
mod why;

pub fn cards(snap: &Snapshot, hist: &History, fold: &FoldState) -> Vec<CardModel> {
    let mut out = vec![cpu(snap, hist), memory(snap, hist)];
    out.extend(disk(snap, hist));
    out.extend(network(snap, hist));
    out.extend(sensors::temperature(snap, hist));
    out.extend(sensors::battery(snap, hist));
    out.extend(sensors::gpu(snap, hist));
    out.push(why::why_card(snap, fold.is_expanded(CardId::Why)));
    for c in &mut out {
        c.expanded = fold.is_expanded(c.id);
        if c.expanded {
            c.detail = match c.id {
                CardId::Cpu => detail::cpu(snap, hist),
                CardId::Memory => detail::memory(snap, hist),
                CardId::Disk => detail::disk(snap, hist),
                CardId::Network => detail::network(snap, hist),
                CardId::Temperature => detail::temperature(snap, hist),
                CardId::Battery => detail::battery(snap, hist),
                CardId::Gpu => detail::gpu(snap, hist),
                CardId::Why => why::rows(snap),
                CardId::Processes => Vec::new(),
            };
        }
    }
    out
}

pub(super) fn card(
    id: CardId,
    title: &str,
    accent: Token,
    value: String,
    subtitle: String,
) -> CardModel {
    CardModel {
        id,
        title: title.to_owned(),
        value,
        subtitle,
        accent,
        chart: None,
        detail: Vec::new(),
        expanded: false,
    }
}

fn cpu(s: &Snapshot, h: &History) -> CardModel {
    let n = s.cpu.per_core.len();
    let sub = if n > 0 {
        format!("{n} cores")
    } else {
        String::new()
    };
    let mut c = card(
        CardId::Cpu,
        "CPU",
        Token::AccentCpu,
        percent(s.cpu.total_pct),
        sub,
    );
    c.chart = percent_chart(h, SeriesId::CpuTotal);
    c
}

fn memory(s: &Snapshot, h: &History) -> CardModel {
    let m = &s.mem;
    let pct = if m.total > 0 {
        m.used as f32 * 100.0 / m.total as f32
    } else {
        0.0
    };
    let sub = format!("{} of {}", percent(pct), bytes(m.total));
    let mut c = card(
        CardId::Memory,
        "Memory",
        Token::AccentMem,
        bytes(m.used),
        sub,
    );
    c.chart = percent_chart(h, SeriesId::MemUsed);
    c
}

/// The filesystem that is fullest answers "am I running out of room"; the chart follows the
/// device that moves the most data right now.
fn disk(s: &Snapshot, h: &History) -> Option<CardModel> {
    if s.disks.is_empty() && s.fs.is_empty() {
        return None;
    }
    let read: f64 = s.disks.iter().map(|d| d.read_bps).sum();
    let write: f64 = s.disks.iter().map(|d| d.write_bps).sum();
    let value = format!("read {}  write {}", rate(read), rate(write));
    let share = |f: &&pulse_core::FsSample| f.used as f64 / f.total.max(1) as f64;
    let sub =
        s.fs.iter()
            .max_by(|a, b| share(a).total_cmp(&share(b)))
            .map_or(String::new(), |f| {
                format!("{} {} full", f.mount, percent(share(&f) as f32 * 100.0))
            });
    let mut c = card(CardId::Disk, "Disk", Token::AccentDisk, value, sub);
    let busiest = s
        .disks
        .iter()
        .max_by(|a, b| (a.read_bps + a.write_bps).total_cmp(&(b.read_bps + b.write_bps)));
    c.chart = busiest.and_then(|d| rate_chart(h, SeriesId::DiskRead(d.dev.clone())));
    Some(c)
}

/// Loopback is not network traffic the user cares about; it is shown only when nothing else is.
fn network(s: &Snapshot, h: &History) -> Option<CardModel> {
    let real: Vec<_> = s.nets.iter().filter(|n| n.iface != "lo").collect();
    let nets = if real.is_empty() {
        s.nets.iter().collect()
    } else {
        real
    };
    let top = nets
        .iter()
        .max_by(|a, b| (a.rx_bps + a.tx_bps).total_cmp(&(b.rx_bps + b.tx_bps)))?;
    let rx: f64 = nets.iter().map(|n| n.rx_bps).sum();
    let tx: f64 = nets.iter().map(|n| n.tx_bps).sum();
    let value = format!("\u{2193} {}  \u{2191} {}", rate(rx), rate(tx));
    let mut c = card(
        CardId::Network,
        "Network",
        Token::AccentNet,
        value,
        top.iface.clone(),
    );
    c.chart = rate_chart(h, SeriesId::NetRx(top.iface.clone()));
    Some(c)
}
