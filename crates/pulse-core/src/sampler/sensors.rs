//! hwmon temperatures. An absent chip or unreadable sensor is simply not listed (EC1).

use std::fs;
use std::path::Path;

use crate::snapshot::TempSample;

fn read_trim(p: &Path) -> Option<String> {
    Some(fs::read_to_string(p).ok()?.trim().to_owned())
}

pub fn read(sys_root: &Path) -> Vec<TempSample> {
    let Ok(dir) = fs::read_dir(sys_root.join("class/hwmon")) else {
        return Vec::new();
    };
    let mut chips: Vec<_> = dir.flatten().map(|e| e.path()).collect();
    chips.sort_by_key(|p| index_of(p, "hwmon"));
    let mut out = Vec::new();
    for chip in chips {
        let name = read_trim(&chip.join("name")).unwrap_or_else(|| "hwmon".into());
        let Ok(files) = fs::read_dir(&chip) else {
            continue;
        };
        let mut inputs: Vec<(u32, std::path::PathBuf)> = files
            .flatten()
            .filter_map(|e| {
                let f = e.file_name().into_string().ok()?;
                let n = f
                    .strip_prefix("temp")?
                    .strip_suffix("_input")?
                    .parse()
                    .ok()?;
                Some((n, e.path()))
            })
            .collect();
        inputs.sort();
        for (n, path) in inputs {
            // Sensors can fail with ENODEV while a device sleeps: skip, never error.
            let Some(milli) = read_trim(&path).and_then(|s| s.parse::<i64>().ok()) else {
                continue;
            };
            let label = read_trim(&chip.join(format!("temp{n}_label")))
                .unwrap_or_else(|| format!("temp{n}"));
            out.push(TempSample {
                label: format!("{name} {label}"),
                celsius: milli as f32 / 1000.0,
            });
        }
    }
    out
}

fn index_of(p: &Path, prefix: &str) -> u32 {
    p.file_name()
        .and_then(|f| f.to_str())
        .and_then(|f| f.strip_prefix(prefix))
        .and_then(|n| n.parse().ok())
        .unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sys")
    }

    #[test]
    fn labels_and_values_match_the_fixture_files() {
        // TC-006: first chip is nvme with temp1 "Composite" = 44850 m degC.
        let t = read(&fixture());
        assert_eq!(
            t[0],
            TempSample {
                label: "nvme Composite".into(),
                celsius: 44.85
            }
        );
        assert!(t.iter().all(|s| s.celsius > -50.0 && s.celsius < 150.0));
        assert!(t.len() > 5);
    }

    #[test]
    fn temp_files_sort_numerically_and_missing_root_is_empty() {
        let dir = std::env::temp_dir().join(format!("pulse-hwmon-{}", std::process::id()));
        let chip = dir.join("class/hwmon/hwmon0");
        fs::create_dir_all(&chip).unwrap();
        fs::write(chip.join("name"), "x\n").unwrap();
        for n in [10, 2] {
            fs::write(chip.join(format!("temp{n}_input")), format!("{n}000\n")).unwrap();
        }
        let t = read(&dir);
        assert_eq!(
            t.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(),
            ["x temp2", "x temp10"]
        );
        fs::remove_dir_all(&dir).unwrap();
        assert!(read(Path::new("/nonexistent-pulse")).is_empty());
    }
}
