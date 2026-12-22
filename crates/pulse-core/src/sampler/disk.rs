//! `/proc/diskstats` rates (BL-002) and per-filesystem usage (TC-005).

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

use super::mounts::{self, Vfs};
use crate::clock::{self, Now};
use crate::snapshot::{DiskSample, FsSample};

const SECTOR: f64 = 512.0;

/// Whole devices only: partitions would double-count the same I/O.
fn is_whole_disk(name: &str) -> bool {
    const SKIP: [&str; 6] = ["loop", "ram", "zram", "sr", "fd", "dm-"];
    if SKIP.iter().any(|p| name.starts_with(p)) {
        return false;
    }
    let digits_end = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if name.starts_with("nvme") || name.starts_with("mmcblk") {
        return !(digits_end.ends_with('p') && digits_end.len() < name.len());
    }
    digits_end.len() == name.len()
}

#[derive(Clone, Copy)]
struct Counters {
    rd: u64,
    wr: u64,
    io_ms: u64,
}

fn parse(text: &str) -> Vec<(String, Counters)> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_ascii_whitespace().collect();
            let n = |i: usize| f.get(i)?.parse::<u64>().ok();
            if f.len() < 13 || !is_whole_disk(f[2]) {
                return None;
            }
            Some((
                f[2].to_owned(),
                Counters {
                    rd: n(5)?,
                    wr: n(9)?,
                    io_ms: n(12)?,
                },
            ))
        })
        .collect()
}

pub struct DiskReader {
    prev: HashMap<String, Counters>,
    last: HashMap<String, (f64, f64)>,
    at: Option<Instant>,
    statvfs: fn(&str) -> Option<Vfs>,
}

impl Default for DiskReader {
    fn default() -> Self {
        Self::with_statvfs(mounts::statvfs)
    }
}

impl DiskReader {
    /// Tests inject a fake so fixture mounts do not read the host's real usage.
    pub fn with_statvfs(statvfs: fn(&str) -> Option<Vfs>) -> Self {
        Self {
            prev: HashMap::new(),
            last: HashMap::new(),
            at: None,
            statvfs,
        }
    }

    pub fn read_devices(&mut self, proc_root: &Path, now: Now, detail: bool) -> Vec<DiskSample> {
        let Ok(text) = fs::read_to_string(proc_root.join("diskstats")) else {
            return Vec::new();
        };
        let stamp = now();
        let secs = clock::secs_between(self.at, stamp);
        self.at = Some(stamp);
        let now = parse(&text);
        let out = now
            .iter()
            .map(|(dev, c)| {
                let delta = self.prev.get(dev).and_then(|p| {
                    let (r, w) = (c.rd.checked_sub(p.rd)?, c.wr.checked_sub(p.wr)?);
                    (secs > 0.0).then(|| {
                        (
                            r as f64 * SECTOR / secs,
                            w as f64 * SECTOR / secs,
                            c.io_ms.saturating_sub(p.io_ms),
                        )
                    })
                });
                if let Some((r, w, _)) = delta {
                    self.last.insert(dev.clone(), (r, w));
                }
                let (read_bps, write_bps) = self.last.get(dev).copied().unwrap_or_default();
                let busy = delta
                    .filter(|_| detail)
                    .map(|(_, _, ms)| (ms as f64 / (secs * 10.0)).min(100.0) as f32);
                DiskSample {
                    dev: dev.clone(),
                    read_bps,
                    write_bps,
                    busy_pct: busy,
                    fresh: delta.is_some(),
                }
            })
            .collect();
        self.prev = now.into_iter().collect();
        self.last.retain(|k, _| self.prev.contains_key(k));
        out
    }

    pub fn read_fs(&self, proc_root: &Path, sys_root: &Path) -> Vec<FsSample> {
        mounts::filesystems(proc_root, sys_root, self.statvfs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock;

    #[test]
    fn partitions_and_virtual_devices_are_skipped() {
        for d in ["nvme0n1", "sda", "mmcblk0", "vdb"] {
            assert!(is_whole_disk(d), "{d}");
        }
        for d in [
            "nvme0n1p1",
            "sda1",
            "mmcblk0p2",
            "loop0",
            "zram0",
            "dm-0",
            "sr0",
        ] {
            assert!(!is_whole_disk(d), "{d}");
        }
    }

    fn stats(rd: u64, wr: u64, io: u64) -> String {
        format!("259 0 sda 1 0 {rd} 0 1 0 {wr} 0 0 {io} 0\n")
    }

    #[test]
    fn rates_use_measured_dt_and_a_reset_keeps_the_last_value_unfresh() {
        // TC-004: 2 sectors/s read -> sectors*512/1.3 s; a smaller counter is a reset.
        let dir = std::env::temp_dir().join(format!("pulse-disk-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut r = DiskReader::default();
        let mut at = clock::scripted(Instant::now(), &[0.0, 1.3, 2.3]);
        let put = |s: String| fs::write(dir.join("diskstats"), s).unwrap();
        put(stats(1000, 0, 0));
        assert!(!r.read_devices(&dir, &mut at, true)[0].fresh);
        put(stats(1130, 26, 650));
        let d = &r.read_devices(&dir, &mut at, true)[0];
        assert!(d.fresh);
        assert!(
            (d.read_bps - 130.0 * 512.0 / 1.3).abs() < 1e-6
                && (d.write_bps - 26.0 * 512.0 / 1.3).abs() < 1e-6
        );
        assert!(
            (d.busy_pct.unwrap() - 50.0).abs() < 1e-3,
            "650 ms busy in 1.3 s"
        );
        put(stats(5, 5, 0));
        let reset = &r.read_devices(&dir, &mut at, true)[0];
        assert!(!reset.fresh);
        assert_eq!(
            reset.read_bps, d.read_bps,
            "BL-002: last value kept, nothing negative or spiking"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
