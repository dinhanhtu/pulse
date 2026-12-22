//! The numbers behind a finding, as short lines a person can check against another tool.

use pulse_core::diag::finding::HeldBackReason;
use pulse_core::diag::{Evidence, Finding};

use crate::format::{bytes, percent};

pub(super) fn lines(f: &Finding) -> Vec<String> {
    f.evidence.iter().map(line).collect()
}

fn line(e: &Evidence) -> String {
    match e {
        Evidence::Psi { some10, full10 } => {
            let all = full10.map_or(String::new(), |f| format!(" (all stuck {})", percent(f)));
            format!("Waiting {} of the time{all}", percent(*some10))
        }
        Evidence::Swap { in_pps, out_pps } => {
            format!("Swapping {out_pps:.0} pages/s out, {in_pps:.0} in")
        }
        Evidence::Reclaim { direct_pps } => {
            format!("Freeing memory on demand, {direct_pps:.0} pages/s")
        }
        Evidence::Faults { major_pps } => format!("{major_pps:.0} major page faults/s"),
        Evidence::UnitSwap { bytes: b } => format!("{} of it is in swap", bytes(*b)),
        Evidence::Disk {
            dev,
            await_ms,
            iops,
            in_flight,
            nr_requests,
            ..
        } => match await_ms {
            Some(ms) => format!("{dev}: {ms:.0} ms per request, {iops:.0} requests/s"),
            None => format!("{dev}: {in_flight} of {nr_requests} queue slots in use"),
        },
        Evidence::Throttle { events, ms_per_10s } => {
            format!("Throttled {events} times, {ms_per_10s:.0} ms in 10 s")
        }
        Evidence::HeldBack {
            reason,
            cur_khz,
            max_khz,
            governor,
        } => {
            let ghz = |k: &u32| f64::from(*k) / 1e6;
            match reason {
                HeldBackReason::Governor => {
                    format!(
                        "Governor {governor} holds the clock at {:.1} GHz",
                        ghz(cur_khz)
                    )
                }
                HeldBackReason::ScalingMax => {
                    format!("The clock is capped at {:.1} GHz", ghz(max_khz))
                }
                HeldBackReason::NoTurbo => "Turbo is switched off".to_owned(),
                HeldBackReason::BoostOff => "Boost is switched off".to_owned(),
            }
        }
        Evidence::Irq {
            label,
            per_s,
            total_per_s,
            ..
        } => {
            format!("{label}: {per_s:.0}/s ({total_per_s:.0}/s in all)")
        }
        Evidence::Gpu {
            busy_pct,
            cur_mhz,
            max_mhz,
            ..
        } => match (busy_pct, cur_mhz, max_mhz) {
            (Some(b), ..) => format!("GPU {b:.0}% busy"),
            (None, Some(c), Some(m)) => format!("GPU clock {c} of {m} MHz"),
            _ => "GPU busy".to_owned(),
        },
    }
}

/// The unit and, when known, its busiest process. The root has no name worth showing.
pub(super) fn who(f: &Finding) -> Option<String> {
    let unit = f
        .unit
        .as_ref()
        .filter(|u| u.0.len() > 1 || u.0.first().is_some_and(|c| !c.is_empty()))?;
    Some(match &f.process {
        Some(p) => format!("Mostly {} ({p})", unit.name()),
        None => format!("Mostly {}", unit.name()),
    })
}
