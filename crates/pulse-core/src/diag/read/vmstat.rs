//! `/proc/vmstat`: swap, reclaim and fault counters. All are cumulative; the engine takes deltas.

use std::path::Path;

use super::text;
use crate::diag::avail::{Avail, Source};
use crate::diag::types::VmCounters;

fn parse(text: &str) -> Option<VmCounters> {
    let (mut swapin, mut swapout, mut major, mut scan) = (None, None, None, None);
    let mut stall: Option<u64> = None;
    for l in text.lines() {
        let mut f = l.split_ascii_whitespace();
        let (Some(k), Some(v)) = (f.next(), f.next()) else {
            continue;
        };
        let Ok(v) = v.parse::<u64>() else { return None };
        match k {
            "pswpin" => swapin = Some(v),
            "pswpout" => swapout = Some(v),
            "pgmajfault" => major = Some(v),
            "pgscan_direct" => scan = Some(v),
            _ if k.starts_with("allocstall") => stall = Some(stall.unwrap_or(0) + v),
            _ => {}
        }
    }
    Some(VmCounters {
        pswpin: swapin?,
        pswpout: swapout?,
        pgmajfault: major?,
        allocstall: stall?,
        pgscan_direct: scan?,
    })
}

pub fn read(proc: &Path) -> Avail<VmCounters> {
    Avail::of(
        Source::Vmstat,
        text(&proc.join("vmstat")).and_then(|t| parse(&t)),
    )
}
