//! `/proc/meminfo` -> bytes (TC-003).

use std::fs;
use std::path::Path;

use crate::snapshot::MemSample;

const KB: u64 = 1024;

fn parse(text: &str) -> MemSample {
    let get = |key: &str| -> Option<u64> {
        let rest = text
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))?;
        Some(rest.split_ascii_whitespace().next()?.parse::<u64>().ok()? * KB)
    };
    let total = get("MemTotal").unwrap_or(0);
    let free = get("MemFree").unwrap_or(0);
    let buffers = get("Buffers").unwrap_or(0);
    let cached = get("Cached").unwrap_or(0);
    // Kernels before 3.14 lack MemAvailable; free + buffers + cache is the usual estimate.
    let available = get("MemAvailable").unwrap_or(free + buffers + cached);
    let swap_total = get("SwapTotal").unwrap_or(0);
    MemSample {
        total,
        used: total.saturating_sub(available),
        cached,
        buffers,
        available,
        swap_total,
        swap_used: swap_total.saturating_sub(get("SwapFree").unwrap_or(0)),
    }
}

pub fn read(proc_root: &Path) -> MemSample {
    fs::read_to_string(proc_root.join("meminfo"))
        .map(|t| parse(&t))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_equal_meminfo_in_bytes() {
        let m = parse(
            "MemTotal: 1000 kB\nMemFree: 100 kB\nMemAvailable: 400 kB\nBuffers: 10 kB\n\
             Cached: 200 kB\nSwapTotal: 500 kB\nSwapFree: 300 kB\n",
        );
        assert_eq!(
            (m.total, m.available, m.used),
            (1000 * KB, 400 * KB, 600 * KB)
        );
        assert_eq!((m.buffers, m.cached), (10 * KB, 200 * KB));
        assert_eq!((m.swap_total, m.swap_used), (500 * KB, 200 * KB));
    }

    #[test]
    fn missing_available_falls_back_and_missing_file_is_empty() {
        let m = parse("MemTotal: 1000 kB\nMemFree: 100 kB\nBuffers: 10 kB\nCached: 200 kB\n");
        assert_eq!(m.available, 310 * KB);
        assert_eq!(read(Path::new("/nonexistent-pulse")), MemSample::default());
    }

    #[test]
    fn real_fixture_is_consistent() {
        let m = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/proc"));
        assert!(m.total > 0 && m.used <= m.total && m.available <= m.total);
    }
}
