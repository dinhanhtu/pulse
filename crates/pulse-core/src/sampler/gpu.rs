//! Unprivileged GPU utilisation: only amdgpu's `gpu_busy_percent` qualifies (E-1). Intel and
//! NVIDIA expose no counter a normal user can read, so no card is shown for them.

use std::fs;
use std::path::Path;

use crate::snapshot::GpuSample;

pub fn read(sys_root: &Path) -> Option<GpuSample> {
    let mut cards: Vec<_> = fs::read_dir(sys_root.join("class/drm"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    cards.sort();
    cards.iter().find_map(|c| {
        let v: f32 = fs::read_to_string(c.join("device/gpu_busy_percent"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        Some(GpuSample {
            util_pct: v.clamp(0.0, 100.0),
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
        fs::create_dir_all(root.join("class/drm/card0/device")).unwrap();
        assert_eq!(read(&root), None);
        fs::write(root.join("class/drm/card0/device/gpu_busy_percent"), "37\n").unwrap();
        assert_eq!(read(&root), Some(GpuSample { util_pct: 37.0 }));
        fs::remove_dir_all(&root).unwrap();
        // The captured host is Intel: the fixture has no counter.
        let fx = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sys");
        assert_eq!(read(&fx), None);
    }
}
