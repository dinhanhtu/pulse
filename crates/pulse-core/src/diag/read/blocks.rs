//! `/sys/block/*/{stat,queue/nr_requests}`: per-device latency counters and queue depth.

use std::fs;
use std::path::Path;

use super::{num, text};
use crate::diag::avail::{Avail, Source};
use crate::diag::types::{BlockStat, DeviceClass};

/// `/sys/block` lists whole devices only (partitions are children), but also virtual ones.
fn is_real(dev: &str) -> bool {
    const SKIP: [&str; 6] = ["loop", "ram", "zram", "sr", "fd", "dm-"];
    !SKIP.iter().any(|p| dev.starts_with(p))
}

/// Fields of the kernel's block `stat` file: 0 read ios, 3 read ticks, 4 write ios, 7 write
/// ticks, 8 in flight, 9 io ticks.
fn parse(dev: &str, stat: &str, nr_requests: u32) -> Option<BlockStat> {
    let f: Vec<u64> = stat
        .split_ascii_whitespace()
        .map(|w| w.parse().ok())
        .collect::<Option<_>>()?;
    if f.len() < 10 {
        return None;
    }
    Some(BlockStat {
        dev: dev.to_owned(),
        class: DeviceClass::of(dev),
        ios: f[0] + f[4],
        ticks_ms: f[3] + f[7],
        io_ticks_ms: f[9],
        in_flight: u32::try_from(f[8]).ok()?,
        nr_requests,
    })
}

pub fn read(sys: &Path) -> Avail<Vec<BlockStat>> {
    let Ok(dir) = fs::read_dir(sys.join("block")) else {
        return Avail::Unavailable(Source::Blocks);
    };
    let mut out: Vec<BlockStat> = dir
        .flatten()
        .filter_map(|e| {
            let dev = e.file_name().to_string_lossy().into_owned();
            if !is_real(&dev) {
                return None;
            }
            let nr = num(&e.path().join("queue/nr_requests")).unwrap_or(0);
            parse(&dev, &text(&e.path().join("stat"))?, nr)
        })
        .collect();
    out.sort_by(|a, b| a.dev.cmp(&b.dev));
    if out.is_empty() {
        Avail::Unavailable(Source::Blocks)
    } else {
        Avail::Ok(out)
    }
}
