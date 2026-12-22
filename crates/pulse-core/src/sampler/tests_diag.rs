//! FR-024, FR-025: the diagnostic reads happen only while the card is open, on their own cadence.
//! The clock is scripted per cycle; the fixture trees are the generic ones from `tests/fixtures`.

use super::*;
use crate::diag::FindingKind;
use std::path::PathBuf;

fn fixture(case: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/diag")
        .join(case)
}

struct Rig {
    s: Sampler,
    ms: Arc<AtomicU64>,
}

impl Rig {
    fn new(case: &str, interval_ms: u64) -> Self {
        let d = fixture(case);
        let cfg = SamplerConfig {
            interval: Duration::from_millis(interval_ms),
            history_cap: 300,
            procfs_root: d.join("proc"),
            sysfs_root: d.join("sys"),
        };
        let ms = Arc::new(AtomicU64::new(0));
        let (base, shared) = (Instant::now(), ms.clone());
        let clock = Box::new(move || base + Duration::from_millis(shared.load(Ordering::SeqCst)));
        Self {
            s: Sampler::with_clock(cfg, |_| None, clock).unwrap(),
            ms,
        }
    }

    fn open(&mut self, on: bool) {
        self.s.set_visible(VisibleSet {
            why_slow: on,
            ..VisibleSet::default()
        });
    }

    fn at(&mut self, t_ms: u64) -> Arc<Snapshot> {
        self.ms.store(t_ms, Ordering::SeqCst);
        self.s.sample()
    }
}

#[test]
fn a_folded_card_reads_nothing_and_leaves_the_snapshot_empty() {
    let mut rig = Rig::new("calm", 1000);
    for i in 1..=10 {
        assert!(rig.at(i * 1000).diag.is_none());
    }
    assert_eq!(rig.s.diag_reads(), 0);
}

#[test]
fn an_open_card_reads_on_the_first_cycle_then_every_second_cycle_and_repeats_the_arc_between() {
    let mut rig = Rig::new("calm", 1000);
    rig.open(true);
    let first = rig.at(1000).diag.clone().expect("a result while open");
    assert!(
        !first.ready && first.samples == 1,
        "one sample is still warming up"
    );
    let held = rig.at(2000).diag.clone().unwrap();
    assert!(Arc::ptr_eq(&first, &held), "no read between: the same Arc");
    assert_eq!(rig.s.diag_reads(), 1);
    let second = rig.at(3000).diag.clone().unwrap();
    assert!(!Arc::ptr_eq(&first, &second));
    assert!(second.ready && second.samples == 2);
    assert_eq!(rig.s.diag_reads(), 2);
}

#[test]
fn at_a_five_second_interval_every_cycle_reads() {
    let mut rig = Rig::new("calm", 5000);
    rig.open(true);
    for i in 1..=4 {
        rig.at(i * 5000);
    }
    assert_eq!(rig.s.diag_reads(), 4);
}

#[test]
fn folding_or_hiding_stops_the_reads_and_reopening_starts_from_one_sample() {
    let mut rig = Rig::new("calm", 1000);
    rig.open(true);
    for i in 1..=5 {
        rig.at(i * 1000);
    }
    let reads = rig.s.diag_reads();
    rig.open(false);
    for i in 6..=12 {
        assert!(rig.at(i * 1000).diag.is_none());
    }
    assert_eq!(rig.s.diag_reads(), reads, "a hidden window reads nothing");
    rig.open(true);
    let again = rig.at(13_000).diag.clone().unwrap();
    assert_eq!(again.samples, 1, "warm-up restarts");
    assert!(!again.ready);
}

#[test]
fn a_pressured_host_gets_its_finding_once_three_samples_have_passed() {
    let mut rig = Rig::new("busy-mem", 1000);
    rig.open(true);
    let kinds = |s: &Snapshot| {
        s.diag
            .as_ref()
            .unwrap()
            .findings
            .iter()
            .map(|f| f.kind)
            .collect::<Vec<_>>()
    };
    assert!(kinds(&rig.at(1000)).is_empty());
    for t in [2000, 3000, 4000, 5000] {
        rig.at(t);
    }
    assert_eq!(kinds(&rig.at(6000)), [FindingKind::MemoryPressure]);
}

#[test]
fn the_cheap_sections_keep_their_cadence_while_the_card_is_open() {
    let mut rig = Rig::new("calm", 1000);
    rig.open(true);
    assert_eq!(rig.at(1000).seq, 1);
    assert_eq!(rig.at(2000).seq, 2);
    assert_eq!(
        rig.s
            .history()
            .series(&crate::history::SeriesId::MemUsed)
            .len(),
        2
    );
}
