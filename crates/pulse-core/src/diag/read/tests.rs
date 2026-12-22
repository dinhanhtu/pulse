use std::path::PathBuf;

use super::*;
use crate::diag::avail::{Avail, Source};
use crate::diag::types::DeviceClass;

fn fx(case: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/diag")
        .join(case)
}

pub(super) fn proc(case: &str) -> PathBuf {
    fx(case).join("proc")
}

pub(super) fn sys(case: &str) -> PathBuf {
    fx(case).join("sys")
}

#[test]
fn psi_parses_some_and_full() {
    let p = psi::read_sys(&proc("busy-cpu")).ok().cloned().unwrap();
    assert_eq!(p.cpu.some.avg10, 55.0);
    assert_eq!(p.cpu.some.total_us, 90_000_000);
    assert_eq!(p.io.full.unwrap().avg10, 0.0);
}

#[test]
fn psi_line_without_full_is_none_not_zero() {
    let p = psi::parse("some avg10=1.50 avg60=0.00 avg300=0.00 total=7\n").unwrap();
    assert_eq!(p.some.avg10, 1.5);
    assert!(p.full.is_none());
}

#[test]
fn psi_missing_or_malformed_is_unavailable() {
    assert_eq!(
        psi::read_sys(&proc("bare")),
        Avail::Unavailable(Source::Psi)
    );
    assert_eq!(
        psi::read_sys(&proc("malformed")),
        Avail::Unavailable(Source::Psi)
    );
    assert!(psi::parse("some avg10=abc avg60=0 avg300=0 total=1").is_none());
}

#[test]
fn vmstat_sums_allocstall_and_reads_swap_and_faults() {
    let v = vmstat::read(&proc("calm")).ok().cloned().unwrap();
    assert_eq!(
        (v.pswpin, v.pswpout, v.pgmajfault, v.pgscan_direct),
        (10, 20, 50, 40)
    );
    assert_eq!(v.allocstall, 6);
}

#[test]
fn vmstat_malformed_is_unavailable() {
    assert_eq!(
        vmstat::read(&proc("malformed")),
        Avail::Unavailable(Source::Vmstat)
    );
    assert_eq!(
        vmstat::read(&proc("bare")),
        Avail::Unavailable(Source::Vmstat)
    );
}

#[test]
fn interrupts_total_sources_and_softirqs() {
    let i = irq::read(&proc("calm")).ok().cloned().unwrap();
    assert_eq!(i.total, 1_105_613);
    assert_eq!((i.net_rx, i.timer), (11_000, 150_000));
    assert_eq!(
        (i.sources[0].label.as_str(), i.sources[0].count),
        ("LOC", 1_100_000)
    );
    let st = i.sources.iter().find(|s| s.label == "storage-q1").unwrap();
    assert_eq!(st.count, 4600);
}

#[test]
fn interrupts_keep_at_most_the_busiest_sources() {
    let mut text = String::from("           CPU0\n");
    for n in 0..200 {
        text.push_str(&format!("{n:3}: {:10}   PCI-MSI  edge  dev{n}\n", n * 10));
    }
    let i = irq::parse(&text, "").unwrap();
    assert_eq!(i.sources.len(), irq::MAX_SOURCES);
    assert_eq!(i.sources[0].label, "dev199");
}

#[test]
fn interrupts_malformed_is_unavailable() {
    assert_eq!(
        irq::read(&proc("malformed")),
        Avail::Unavailable(Source::Interrupts)
    );
}

#[test]
fn throttle_counts_core_and_package() {
    let t = throttle::read(&sys("throttled")).ok().cloned().unwrap();
    assert_eq!((t.count, t.time_ms), (7, 1500));
    let calm = throttle::read(&sys("calm")).ok().cloned().unwrap();
    assert_eq!((calm.count, calm.time_ms), (0, 0));
}

#[test]
fn throttle_absent_is_unavailable() {
    assert_eq!(
        throttle::read(&sys("bare")),
        Avail::Unavailable(Source::Throttle)
    );
}

#[test]
fn freq_reads_current_maximum_governor_and_turbo() {
    let f = freq::read(&sys("calm")).ok().cloned().unwrap();
    assert_eq!(
        (f.cur_khz, f.max_khz, f.cpuinfo_max_khz),
        (2_400_000, 4_000_000, 4_000_000)
    );
    assert_eq!(f.governor, "powersave");
    assert_eq!((f.no_turbo, f.boost), (Some(false), None));
    assert_eq!(f.epp.as_deref(), Some("balance_performance"));
}

#[test]
fn freq_sees_a_lowered_maximum_and_no_turbo() {
    let f = freq::read(&sys("held-back")).ok().cloned().unwrap();
    assert_eq!(f.max_khz, 1_800_000);
    assert_eq!(f.no_turbo, Some(true));
    assert_eq!(
        freq::read(&sys("bare")),
        Avail::Unavailable(Source::Cpufreq)
    );
}

#[test]
fn blocks_list_whole_devices_with_counters() {
    let b = blocks::read(&sys("calm")).ok().cloned().unwrap();
    let names: Vec<_> = b.iter().map(|d| d.dev.as_str()).collect();
    assert_eq!(names, ["blk0", "nvme0n1"]);
    assert_eq!(
        (b[0].ios, b[0].ticks_ms, b[0].io_ticks_ms),
        (1500, 3500, 3000)
    );
    assert_eq!(
        (b[0].in_flight, b[0].nr_requests, b[0].class),
        (0, 64, DeviceClass::Other)
    );
    assert_eq!(
        (b[1].in_flight, b[1].nr_requests, b[1].class),
        (1, 1023, DeviceClass::Nvme)
    );
}

#[test]
fn blocks_unparsable_is_unavailable() {
    assert_eq!(
        blocks::read(&sys("malformed")),
        Avail::Unavailable(Source::Blocks)
    );
    assert_eq!(
        blocks::read(&sys("bare")),
        Avail::Unavailable(Source::Blocks)
    );
}
