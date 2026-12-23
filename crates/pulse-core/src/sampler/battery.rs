//! First `power_supply` device of type Battery (E-1: absent battery means no card).

use std::fs;
use std::path::Path;

use crate::snapshot::BatterySample;

fn num(dir: &Path, name: &str) -> Option<f64> {
    fs::read_to_string(dir.join(name)).ok()?.trim().parse().ok()
}

fn text(dir: &Path, name: &str) -> Option<String> {
    Some(fs::read_to_string(dir.join(name)).ok()?.trim().to_owned())
}

pub fn read(sys_root: &Path) -> Option<BatterySample> {
    let mut devs: Vec<_> = fs::read_dir(sys_root.join("class/power_supply"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    devs.sort();
    let dir = devs
        .into_iter()
        .find(|d| text(d, "type").as_deref() == Some("Battery"))?;
    let status = text(&dir, "status").unwrap_or_default();
    let charging = status == "Charging";
    let pct = num(&dir, "capacity")? as f32;
    // Energy is in uWh and power in uW; charge in uAh and current in uA. Their ratio is hours
    // either way, so the estimate does not need the voltage.
    let (now, full, rate) = match (num(&dir, "energy_now"), num(&dir, "power_now")) {
        (Some(n), Some(p)) => (n, num(&dir, "energy_full"), p),
        _ => (
            num(&dir, "charge_now")?,
            num(&dir, "charge_full"),
            num(&dir, "current_now").unwrap_or(0.0),
        ),
    };
    let watts = num(&dir, "power_now").map(|p| (p / 1e6) as f32);
    let remaining = if charging {
        full.map(|f| (f - now).max(0.0))
    } else {
        Some(now)
    };
    let eta_min = (rate > 0.0 && (charging || status == "Discharging"))
        .then(|| remaining.map(|r| (r / rate * 60.0).round() as u32))
        .flatten();
    let design = num(&dir, "energy_full_design").or_else(|| num(&dir, "charge_full_design"));
    let health_pct = match (full, design) {
        (Some(f), Some(d)) if d > 0.0 => Some((f / d * 100.0).clamp(0.0, 100.0) as f32),
        _ => None,
    };
    let cycles = num(&dir, "cycle_count")
        .filter(|c| *c >= 0.0)
        .map(|c| c.round() as u32);
    Some(BatterySample {
        pct,
        charging,
        watts: watts.filter(|w| *w > 0.0),
        eta_min,
        health_pct,
        cycles,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, files: &[(&str, &str)]) {
        fs::create_dir_all(dir).unwrap();
        for (k, v) in files {
            fs::write(dir.join(k), v).unwrap();
        }
    }

    #[test]
    fn fixture_battery_percent_and_state() {
        // TC-006: the captured BAT0 is full at 100 %, not charging, no estimate.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sys");
        let b = read(&root).unwrap();
        assert_eq!((b.pct, b.charging, b.eta_min), (100.0, false, None));
    }

    #[test]
    fn discharging_and_charging_estimates() {
        let root = std::env::temp_dir().join(format!("pulse-bat-{}", std::process::id()));
        let bat = root.join("class/power_supply/BAT0");
        let base = [
            ("type", "Battery\n"),
            ("capacity", "50\n"),
            ("energy_full", "60000000\n"),
            ("energy_now", "30000000\n"),
            ("power_now", "15000000\n"),
        ];
        write(&bat, &base);
        write(&bat, &[("status", "Discharging\n")]);
        let d = read(&root).unwrap();
        assert_eq!(
            (d.eta_min, d.watts),
            (Some(120), Some(15.0)),
            "30 Wh at 15 W is 2 h"
        );
        write(&bat, &[("status", "Charging\n")]);
        let c = read(&root).unwrap();
        assert!(c.charging);
        assert_eq!(c.eta_min, Some(120), "30 Wh still to fill at 15 W");
        fs::remove_dir_all(&root).unwrap();
        assert!(
            read(&root).is_none(),
            "no power_supply directory means no battery"
        );
    }
}
