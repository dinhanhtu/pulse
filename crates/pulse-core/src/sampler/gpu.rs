//! Unprivileged GPU utilisation: only amdgpu's `gpu_busy_percent` qualifies (E-1). Intel and
//! NVIDIA expose no counter a normal user can read, so no card is shown for them.

use std::fs;
use std::path::Path;

use crate::snapshot::GpuSample;

fn u64_file(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// Active clock line in `amdgpu`'s `pp_dpm_sclk` ends with `*` (e.g. `1: 1200Mhz *`).
fn dpm_clocks(path: &Path) -> (Option<u32>, Option<u32>) {
    let Ok(text) = fs::read_to_string(path) else {
        return (None, None);
    };
    let mut cur = None;
    let mut max = 0u32;
    for line in text.lines() {
        let Some(mhz) = line.split_ascii_whitespace().find_map(|w| {
            w.trim_end_matches("Mhz")
                .parse::<u32>()
                .ok()
                .filter(|_| w.ends_with("Mhz"))
        }) else {
            continue;
        };
        max = max.max(mhz);
        if line.trim_end().ends_with('*') {
            cur = Some(mhz);
        }
    }
    (cur, (max > 0).then_some(max))
}

pub fn read(sys_root: &Path) -> Option<GpuSample> {
    let mut cards: Vec<_> = fs::read_dir(sys_root.join("class/drm"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    cards.sort();
    cards.iter().find_map(|c| {
        let dev = c.join("device");
        let v: f32 = fs::read_to_string(dev.join("gpu_busy_percent"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let (cur_mhz, max_mhz) = dpm_clocks(&dev.join("pp_dpm_sclk"));
        Some(GpuSample {
            util_pct: v.clamp(0.0, 100.0),
            vram_used: u64_file(&dev.join("mem_info_vram_used")),
            vram_total: u64_file(&dev.join("mem_info_vram_total")),
            cur_mhz,
            max_mhz,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_is_read_when_present_and_absent_otherwise() {
        // TC-002: no counter -> None, so the scene builds no GPU card.
        let root = std::env::temp_dir().join(format!("pulse-gpu-{}", std::process::id()));
        let dev = root.join("class/drm/card0/device");
        fs::create_dir_all(&dev).unwrap();
        assert_eq!(read(&root), None);
        fs::write(dev.join("gpu_busy_percent"), "37\n").unwrap();
        fs::write(dev.join("mem_info_vram_used"), "1073741824\n").unwrap();
        fs::write(dev.join("mem_info_vram_total"), "4294967296\n").unwrap();
        fs::write(
            dev.join("pp_dpm_sclk"),
            "0: 500Mhz\n1: 1200Mhz *\n2: 1800Mhz\n",
        )
        .unwrap();
        assert_eq!(
            read(&root),
            Some(GpuSample {
                util_pct: 37.0,
                vram_used: Some(1 << 30),
                vram_total: Some(4 << 30),
                cur_mhz: Some(1200),
                max_mhz: Some(1800),
            })
        );
        fs::remove_dir_all(&root).unwrap();
        // The captured host is Intel: the fixture has no counter.
        let fx = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sys");
        assert_eq!(read(&fx), None);
    }
}
