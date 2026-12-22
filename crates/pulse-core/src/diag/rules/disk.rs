//! FR-011: a slow block device: average wait from tick and I/O deltas, or a full queue.

use super::table::{CLEAR_SHARE, DISK_AWAIT_MS, DISK_MIN_IOPS, QUEUE_SHARE};
use super::{Raw, Window};
use crate::diag::finding::{Evidence, Severity};
use crate::diag::types::BlockStat;

struct Reading {
    ev: Evidence,
    await_ms: Option<f32>,
    queue: f32,
}

fn readings(w: &Window) -> Vec<Reading> {
    let (Some(cur), Some(prev), Some(secs)) = (
        w.cur().and_then(|s| s.blocks.ok()),
        w.prev().and_then(|s| s.blocks.ok()),
        w.secs(),
    ) else {
        return Vec::new();
    };
    cur.iter()
        .filter_map(|b: &BlockStat| {
            let a = prev.iter().find(|p| p.dev == b.dev)?;
            let ios = b.ios.saturating_sub(a.ios) as f32;
            let iops = ios / secs;
            // Wait is only meaningful with enough requests to average over.
            let await_ms =
                (iops >= DISK_MIN_IOPS).then(|| b.ticks_ms.saturating_sub(a.ticks_ms) as f32 / ios);
            let queue = if b.nr_requests == 0 {
                0.0
            } else {
                b.in_flight as f32 / b.nr_requests as f32
            };
            let ev = Evidence::Disk {
                dev: b.dev.clone(),
                class: b.class,
                await_ms,
                iops,
                in_flight: b.in_flight,
                nr_requests: b.nr_requests,
            };
            Some(Reading {
                ev,
                await_ms,
                queue,
            })
        })
        .collect()
}

/// Worst device by wait, then by queue share, for the IO pressure finding.
pub fn slowest(w: &Window) -> Option<Evidence> {
    let key = |r: &Reading| (r.await_ms.unwrap_or(0.0), r.queue);
    readings(w)
        .into_iter()
        .max_by(|a, b| {
            key(a)
                .partial_cmp(&key(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|r| r.ev)
}

pub fn rule(w: &Window) -> Raw {
    if w.cur().and_then(|s| s.blocks.ok()).is_none() || w.prev().is_none() {
        return Raw::default();
    }
    let all = readings(w);
    let worst = all.iter().max_by(|a, b| {
        a.await_ms
            .unwrap_or(0.0)
            .total_cmp(&b.await_ms.unwrap_or(0.0))
    });
    let wait = worst.and_then(|r| r.await_ms).unwrap_or(0.0);
    let queue = all.iter().map(|r| r.queue).fold(0.0, f32::max);
    let mut raw = Raw::graded(wait, DISK_AWAIT_MS);
    if queue >= QUEUE_SHARE {
        raw.level = raw.level.max(Some(Severity::Warning));
    }
    raw.below_clear &= queue < QUEUE_SHARE * CLEAR_SHARE;
    raw.evidence.extend(slowest(w));
    raw
}
