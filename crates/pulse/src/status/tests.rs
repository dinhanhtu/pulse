use std::sync::Arc;
use std::time::Duration;

use pulse_core::diag::{CalmFacts, Diagnosis, Evidence, Finding, FindingKind, Severity};
use pulse_core::snapshot::{BatterySample, CoreSample, CpuSample, MemSample, Snapshot};
use pulse_core::sysinfo::{NetLinkInfo, SystemInfo, WirelessInfo};

fn sample_snapshot() -> Snapshot {
    Snapshot {
        seq: 2,
        dt: Duration::from_secs(1),
        cpu: CpuSample {
            total_pct: 42.5,
            per_core: vec![CoreSample {
                pct: 42.5,
                freq_khz: Some(2_400_000),
            }],
            fresh: true,
        },
        mem: MemSample {
            total: 16 * 1024 * 1024 * 1024,
            used: 8 * 1024 * 1024 * 1024,
            available: 8 * 1024 * 1024 * 1024,
            ..Default::default()
        },
        battery: Some(BatterySample {
            pct: 80.0,
            charging: false,
            watts: Some(9.5),
            eta_min: Some(120),
            health_pct: Some(92.0),
            cycles: Some(110),
        }),
        diag: Some(Arc::new(Diagnosis {
            ready: true,
            samples: 2,
            calm: Some(CalmFacts {
                cpu_some10: 1.0,
                memory_some10: 0.0,
                io_some10: 0.5,
            }),
            ..Default::default()
        })),
        ..Default::default()
    }
}

#[test]
fn json_output_has_schema_and_handles_absent_and_escaped_fields() {
    let mut snap = sample_snapshot();
    snap.temps.push(pulse_core::snapshot::TempSample {
        label: "a\"b\\c\n".into(),
        celsius: 55.0,
    });
    let out = super::json::format(&snap, &SystemInfo::default());
    assert!(out.starts_with('{') && out.ends_with('}'));
    assert!(out.contains("\"schema_version\":1"));
    assert!(out.contains("\"system\":{"));
    assert!(out.contains("\"total_pct\":42.50"));
    assert!(out.contains("\"gpu\":null"));
    assert!(out.contains("\"label\":\"a\\\"b\\\\c\\n\""));
    assert!(out.contains("\"why_slow\":{\"ready\":true"));
}

#[test]
fn json_turns_non_finite_numbers_into_null() {
    let mut snap = sample_snapshot();
    snap.cpu.total_pct = f32::NAN;
    let out = super::json::format(&snap, &SystemInfo::default());
    assert!(out.contains("\"total_pct\":null"));
}

#[test]
fn text_output_reuses_why_model_wording() {
    let mut snap = sample_snapshot();
    snap.diag = Some(Arc::new(Diagnosis {
        ready: true,
        samples: 3,
        findings: vec![Finding {
            kind: FindingKind::CpuPressure,
            severity: Severity::Warning,
            evidence: vec![Evidence::Psi {
                some10: 35.0,
                full10: Some(0.0),
            }],
            unit: None,
            process: None,
            raised_at_sample: 1,
        }],
        ..Default::default()
    }));
    let info = SystemInfo {
        manufacturer: Some("LENOVO".into()),
        kernel: Some("6.12.0".into()),
        wireless: vec![WirelessInfo {
            iface: "wlp0s20f3".into(),
            link_quality: Some(60.0),
            signal_dbm: Some(-50.0),
        }],
        links: vec![NetLinkInfo {
            iface: "tailscale0".into(),
            mac: None,
            up: true,
            vpn: true,
        }],
        ..Default::default()
    };
    let out = super::text::format(&snap, &info);
    assert!(out.contains("System: LENOVO"));
    assert!(out.contains("Kernel: 6.12.0"));
    assert!(out.contains("CPU: 42% (1 cores, 2.4 GHz avg)"));
    assert!(out.contains("Memory: 8.0 GiB / 16.0 GiB"));
    assert!(out.contains("Wi-Fi (wlp0s20f3): -50 dBm, quality 60"));
    assert!(out.contains("VPN: tailscale0 (up)"));
    assert!(out.contains("Battery: 80% (on battery, 9.5 W, health 92%, 110 cycles)"));
    assert!(out.contains("Why slow?: Slow: CPU"));
    assert!(out.contains("[Slow] CPU:"));
}

#[test]
fn text_output_prefers_non_loopback_up_interface() {
    let mut snap = sample_snapshot();
    snap.nets = vec![
        pulse_core::snapshot::NetSample {
            iface: "lo".into(),
            rx_bps: 9999.0,
            tx_bps: 9999.0,
            up: true,
            fresh: true,
        },
        pulse_core::snapshot::NetSample {
            iface: "wlp0s20f3".into(),
            rx_bps: 100.0,
            tx_bps: 50.0,
            up: true,
            fresh: true,
        },
    ];
    let out = super::text::format(&snap, &SystemInfo::default());
    assert!(out.contains("Network (wlp0s20f3):"));
}
