//! The single value formatter: both front ends print numbers only through these four (SC-009).

const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];

/// Binary units, three significant digits at most: `0 B`, `1.5 KiB`, `12.3 MiB`, `512 GiB`.
pub fn bytes(n: u64) -> String {
    let mut v = n as f64;
    let mut unit = 0;
    while v >= 1024.0 && unit < UNITS.len() - 1 {
        v /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{n} B")
    } else if v < 100.0 && format!("{v:.1}") != "100.0" {
        format!("{v:.1} {}", UNITS[unit])
    } else {
        format!("{v:.0} {}", UNITS[unit])
    }
}

/// Bytes per second; a negative or non-finite rate reads as zero.
pub fn rate(bps: f64) -> String {
    let n = if bps.is_finite() && bps > 0.0 {
        bps
    } else {
        0.0
    };
    format!("{}/s", bytes(n.round() as u64))
}

/// A share of a whole: one decimal below 10 %, none above, clamped to 0..=100.
pub fn percent(p: f32) -> String {
    trimmed(if p.is_finite() {
        p.clamp(0.0, 100.0)
    } else {
        0.0
    })
}

fn trimmed(p: f32) -> String {
    if p < 9.95 {
        format!("{p:.1}%")
    } else {
        format!("{p:.0}%")
    }
}

/// One core's share, for a process or a unit: a multi-threaded unit really uses 593 %, so unlike
/// `percent` there is no upper clamp (CT-002 1.3). One decimal below 10 %, none above.
pub fn cpu_share(p: f32) -> String {
    trimmed(if p.is_finite() { p.max(0.0) } else { 0.0 })
}

pub fn temp(celsius: f32) -> String {
    if celsius.is_finite() {
        format!("{celsius:.0}\u{b0}C")
    } else {
        "n/a".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_pick_a_unit_and_keep_three_digits() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1023), "1023 B");
        assert_eq!(bytes(1024), "1.0 KiB");
        assert_eq!(bytes(1536), "1.5 KiB");
        assert_eq!(bytes(12_900_000), "12.3 MiB");
        assert_eq!(bytes(512 * 1024 * 1024), "512 MiB");
        assert_eq!(bytes(3 * 1024u64.pow(4)), "3.0 TiB");
    }

    #[test]
    fn bytes_never_print_four_digits_after_rounding() {
        // 1023.96 KiB rounds to 1024.0 at one decimal; it must read as the next unit's edge.
        assert_eq!(bytes(1024 * 1024 - 40), "1024 KiB");
        assert_eq!(bytes(100 * 1024 - 20), "100 KiB");
    }

    #[test]
    fn rates_append_per_second_and_tolerate_bad_input() {
        assert_eq!(rate(1_500_000.0), "1.4 MiB/s");
        assert_eq!(rate(0.0), "0 B/s");
        assert_eq!(rate(-5.0), "0 B/s");
        assert_eq!(rate(f64::NAN), "0 B/s");
        assert_eq!(rate(f64::INFINITY), "0 B/s");
    }

    #[test]
    fn percent_is_clamped_and_trims_decimals_when_large() {
        assert_eq!(percent(0.0), "0.0%");
        assert_eq!(percent(4.24), "4.2%");
        assert_eq!(percent(9.96), "10%");
        assert_eq!(percent(42.4), "42%");
        assert_eq!(percent(140.0), "100%");
        assert_eq!(percent(-3.0), "0.0%");
        assert_eq!(percent(f32::NAN), "0.0%");
    }

    #[test]
    fn cpu_share_is_not_clamped_and_trims_like_percent() {
        assert_eq!(cpu_share(0.0), "0.0%");
        assert_eq!(cpu_share(5.0), "5.0%");
        assert_eq!(cpu_share(9.96), "10%");
        assert_eq!(cpu_share(100.0), "100%");
        assert_eq!(cpu_share(140.0), "140%");
        assert_eq!(cpu_share(593.4), "593%");
        assert_eq!(cpu_share(-3.0), "0.0%");
        assert_eq!(cpu_share(f32::NAN), "0.0%");
        assert_eq!(cpu_share(f32::INFINITY), "0.0%");
    }

    #[test]
    fn temperature_is_whole_degrees() {
        assert_eq!(temp(54.4), "54\u{b0}C");
        assert_eq!(temp(54.6), "55\u{b0}C");
        assert_eq!(temp(f32::NAN), "n/a");
    }
}
