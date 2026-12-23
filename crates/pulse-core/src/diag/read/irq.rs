//! `/proc/interrupts` and `/proc/softirqs`: cumulative counts; the engine takes the rates.

use std::path::Path;

use super::text;
use crate::diag::avail::{Avail, Source};
use crate::diag::types::{IrqCounters, IrqSource};

/// Bound on what is kept per read: a many-core machine lists hundreds of vectors.
pub const MAX_SOURCES: usize = 64;

type IrqRow<'a> = (&'a str, u64, &'a str);

/// One table row: `(name, per-cpu counts summed, text after the counts)`.
fn rows(text: &str) -> Option<(u32, Vec<IrqRow<'_>>)> {
    let mut lines = text.lines();
    let cpus = lines
        .next()?
        .split_ascii_whitespace()
        .filter(|w| w.starts_with("CPU"))
        .count();
    if cpus == 0 {
        return None;
    }
    let mut out = Vec::new();
    for l in lines {
        let Some((name, rest)) = l.split_once(':') else {
            continue;
        };
        let mut w = rest.split_ascii_whitespace();
        let mut sum = 0u64;
        for _ in 0..cpus {
            match w.next() {
                Some(n) => sum += n.parse::<u64>().ok()?,
                None => break,
            }
        }
        let tail = rest
            .trim_start()
            .splitn(cpus + 1, char::is_whitespace)
            .last()
            .unwrap_or("");
        out.push((name.trim(), sum, tail.trim()));
    }
    Some((cpus as u32, out))
}

pub fn parse(interrupts: &str, softirqs: &str) -> Option<IrqCounters> {
    let mut total = 0;
    let mut sources = Vec::new();
    let (cpus, irq_rows) = rows(interrupts)?;
    for (name, count, tail) in irq_rows {
        total += count;
        // Numbered vectors are named by their device (last column); NMI, LOC and the like by themselves.
        let label = if name.chars().all(|c| c.is_ascii_digit()) {
            tail.split_ascii_whitespace().last().unwrap_or(name)
        } else {
            name
        };
        sources.push(IrqSource {
            label: label.to_owned(),
            count,
        });
    }
    sources.sort_by_key(|s| std::cmp::Reverse(s.count));
    sources.truncate(MAX_SOURCES);
    // Softirqs are optional input: without them the two softirq rules simply see zero counts,
    // which the caller treats as unavailable by passing an empty string.
    let soft = rows(softirqs).map(|(_, r)| r).unwrap_or_default();
    let of = |n: &str| soft.iter().find(|r| r.0 == n).map_or(0, |r| r.1);
    Some(IrqCounters {
        cpus,
        total,
        sources,
        net_rx: of("NET_RX"),
        timer: of("TIMER"),
    })
}

pub fn read(proc: &Path) -> Avail<IrqCounters> {
    let soft = text(&proc.join("softirqs"));
    let parsed = text(&proc.join("interrupts"))
        .zip(soft)
        .and_then(|(i, s)| parse(&i, &s));
    Avail::of(Source::Interrupts, parsed)
}
