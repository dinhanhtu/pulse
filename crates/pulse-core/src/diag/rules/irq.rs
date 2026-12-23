//! FR-009: an interrupt storm: one source, all sources, or the NET_RX / TIMER softirqs.

use super::table::{
    CLEAR_SHARE, IRQ_PER_CPU_SOURCE_PER_S, IRQ_SOURCE_PER_S, IRQ_TOTAL_PER_CPU_PER_S,
    IRQ_TOTAL_PER_S, SOFTIRQ_PER_S, SOFTIRQ_TIMER_PER_CPU_PER_S,
};
use super::{Raw, Window};
use crate::diag::finding::{Evidence, IrqClass, Severity};

/// Interrupt rows summed across every logical CPU rather than bound to one device queue.
fn is_per_cpu_source(label: &str) -> bool {
    matches!(label, "LOC" | "RES" | "CAL" | "TLB")
}

pub fn rule(w: &Window) -> Raw {
    let (Some(cur), Some(prev), Some(secs)) = (
        w.cur().and_then(|s| s.irq.ok()),
        w.prev().and_then(|s| s.irq.ok()),
        w.secs(),
    ) else {
        return Raw::default();
    };
    let cpus = cur.cpus.max(1) as f32;
    let total_limit = IRQ_TOTAL_PER_S.max(IRQ_TOTAL_PER_CPU_PER_S * cpus);
    let timer_limit = SOFTIRQ_PER_S.max(SOFTIRQ_TIMER_PER_CPU_PER_S * cpus);
    let source_limit = |label: &str| {
        if is_per_cpu_source(label) {
            IRQ_SOURCE_PER_S.max(IRQ_PER_CPU_SOURCE_PER_S * cpus)
        } else {
            IRQ_SOURCE_PER_S
        }
    };
    let per_s = |a: u64, b: u64| b.saturating_sub(a) as f32 / secs;
    let total = per_s(prev.total, cur.total);
    let net = per_s(prev.net_rx, cur.net_rx);
    let timer = per_s(prev.timer, cur.timer);
    // Pick by share of each source's own limit so multi-core LOC ticks never hide a device storm.
    let top = cur
        .sources
        .iter()
        .filter_map(|s| {
            prev.sources.iter().find(|p| p.label == s.label).map(|p| {
                let rate = per_s(p.count, s.count);
                (s, rate, rate / source_limit(&s.label))
            })
        })
        .max_by(|a, b| a.2.total_cmp(&b.2));
    let single_share = top.map_or(0.0, |t| t.2);
    // Share of each entry threshold; the largest decides, so one number drives raise and clear.
    let share = single_share
        .max(total / total_limit)
        .max(net / SOFTIRQ_PER_S)
        .max(timer / timer_limit);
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
    let (label, class, rate) = if single_share >= 1.0 {
        top.map(|(s, r, _)| (s.label.clone(), IrqClass::of(&s.label), r))
            .unwrap_or_default()
    } else if net >= SOFTIRQ_PER_S {
        ("NET_RX".to_string(), IrqClass::Network, net)
    } else if timer >= timer_limit {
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
