//! FR-009: an interrupt storm: one source, all sources, or the NET_RX / TIMER softirqs.

use super::table::{CLEAR_SHARE, IRQ_SOURCE_PER_S, IRQ_TOTAL_PER_S, SOFTIRQ_PER_S};
use super::{Raw, Window};
use crate::diag::finding::{Evidence, IrqClass, Severity};

pub fn rule(w: &Window) -> Raw {
    let (Some(cur), Some(prev), Some(secs)) = (
        w.cur().and_then(|s| s.irq.ok()),
        w.prev().and_then(|s| s.irq.ok()),
        w.secs(),
    ) else {
        return Raw::default();
    };
    let per_s = |a: u64, b: u64| b.saturating_sub(a) as f32 / secs;
    let total = per_s(prev.total, cur.total);
    let net = per_s(prev.net_rx, cur.net_rx);
    let timer = per_s(prev.timer, cur.timer);
    let top = cur
        .sources
        .iter()
        .filter_map(|s| {
            prev.sources
                .iter()
                .find(|p| p.label == s.label)
                .map(|p| (s, per_s(p.count, s.count)))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    let single = top.map_or(0.0, |t| t.1);
    // Share of each entry threshold; the largest decides, so one number drives raise and clear.
    let share = (single / IRQ_SOURCE_PER_S)
        .max(total / IRQ_TOTAL_PER_S)
        .max(net / SOFTIRQ_PER_S)
        .max(timer / SOFTIRQ_PER_S);
    let mut raw = Raw {
        below_clear: share < CLEAR_SHARE,
        ..Raw::default()
    };
    if share < 1.0 {
        return raw;
    }
    raw.level = Some(if share >= 2.0 {
        Severity::Warning
    } else {
        Severity::Info
    });
    let (label, class, rate) = if single >= IRQ_SOURCE_PER_S {
        top.map(|(s, r)| (s.label.clone(), IrqClass::of(&s.label), r))
            .unwrap_or_default()
    } else if net >= SOFTIRQ_PER_S {
        ("NET_RX".to_string(), IrqClass::Network, net)
    } else if timer >= SOFTIRQ_PER_S {
        ("TIMER".to_string(), IrqClass::Timer, timer)
    } else {
        ("all sources".to_string(), IrqClass::Other, total)
    };
    raw.evidence.push(Evidence::Irq {
        label,
        class,
        per_s: rate,
        total_per_s: total,
    });
    raw
}
