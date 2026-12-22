use std::io;
use std::time::{Duration, Instant};

use pulse_core::*;
use pulse_scene::cards::cards;
use pulse_scene::model::CardModel;
use pulse_scene::{FoldState, ThemeChoice, palette};

use super::cadence::{PLACE_GAP, Throttle};
use super::charts::ChartSet;
use crate::graphics::{ImageId, ImageSink, PixelBuf, Rect};
use crate::layout::{CARD_H, Slot, Want, plan};

pub(super) const CELL: (u16, u16) = (8, 16);

#[derive(Default)]
pub(super) struct Rec {
    pub(super) placed: Vec<(ImageId, Rect, (u32, u32))>,
    pub(super) wiped: usize,
}

impl ImageSink for Rec {
    fn place(&mut self, id: ImageId, rect: Rect, buf: &PixelBuf) -> io::Result<()> {
        self.placed.push((id, rect, (buf.w, buf.h)));
        Ok(())
    }
    fn remove(&mut self, _: ImageId) -> io::Result<()> {
        Ok(())
    }
    fn remove_all(&mut self) -> io::Result<()> {
        self.wiped += 1;
        Ok(())
    }
}

pub(super) fn snap(i: u64) -> Snapshot {
    Snapshot {
        seq: i,
        cpu: CpuSample {
            total_pct: 10.0 + (i * 7 % 60) as f32,
            per_core: vec![CoreSample::default(); 4],
            fresh: true,
        },
        mem: MemSample {
            total: 8 << 30,
            used: (2 + i % 3) << 30,
            available: 5 << 30,
            ..Default::default()
        },
        ..Default::default()
    }
}

pub(super) fn hist(n: u64) -> History {
    let mut h = History::new(300);
    for i in 0..n {
        h.push_cycle(&snap(i), false);
    }
    h
}

pub(super) struct Fix {
    pub(super) models: Vec<CardModel>,
    pub(super) slots: Vec<Slot>,
}

pub(super) fn fix(h: &History) -> Fix {
    let models = cards(&snap(1), h, &FoldState::default());
    let slots = plan(120, 40, &vec![CARD_H; models.len()], Want::default()).slots;
    Fix { models, slots }
}

pub(super) fn drain(set: &mut ChartSet, sink: &mut Rec, mut now: Instant) -> Instant {
    while set.pending() {
        now += PLACE_GAP;
        set.flush(sink, now).unwrap();
    }
    now
}

pub(super) fn charts(f: &Fix) -> usize {
    f.models.iter().filter(|m| m.chart.is_some()).count()
}

#[test]
fn the_throttle_allows_at_most_30_in_any_second() {
    let t0 = Instant::now();
    let mut th = Throttle::new(t0);
    let mut n = 0;
    for ms in 0..1000 {
        let now = t0 + Duration::from_millis(ms);
        if th.ready(now) {
            th.mark(now);
            n += 1;
        }
    }
    assert!((28..=30).contains(&n), "{n} placements in one second");
}

#[test]
fn a_first_update_sends_every_chart_once_at_the_exact_pixel_size() {
    let h = hist(5);
    let f = fix(&h);
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    set.update(&f.slots, &f.models, &h, palette(ThemeChoice::Dark));
    assert!(set.pending());
    let mut sink = Rec::default();
    drain(&mut set, &mut sink, Instant::now());
    assert_eq!(sink.placed.len(), charts(&f));
    for (id, rect, (w, h)) in &sink.placed {
        assert_eq!(*w, u32::from(rect.w) * u32::from(CELL.0), "{id:?}");
        assert_eq!(*h, u32::from(rect.h) * u32::from(CELL.1));
    }
    let mut ids: Vec<u32> = sink.placed.iter().map(|p| p.0.0).collect();
    ids.dedup();
    assert_eq!(ids.len(), sink.placed.len(), "one id per card");
    assert_eq!(set.placed, sink.placed.len() as u64);
}

#[test]
fn an_unchanged_picture_is_not_sent_again() {
    let h = hist(5);
    let f = fix(&h);
    let pal = palette(ThemeChoice::Dark);
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    set.update(&f.slots, &f.models, &h, pal);
    let mut sink = Rec::default();
    let now = drain(&mut set, &mut sink, Instant::now());
    let first = sink.placed.len();
    set.update(&f.slots, &f.models, &h, pal);
    assert!(!set.pending());
    set.flush(&mut sink, now + Duration::from_secs(1)).unwrap();
    assert_eq!(sink.placed.len(), first);
}

#[test]
fn new_history_resends_the_charts_that_moved_with_the_same_ids() {
    let pal = palette(ThemeChoice::Dark);
    let (h1, h2) = (hist(5), hist(6));
    let (f1, f2) = (fix(&h1), fix(&h2));
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    set.update(&f1.slots, &f1.models, &h1, pal);
    let mut sink = Rec::default();
    let now = drain(&mut set, &mut sink, Instant::now());
    let before: Vec<ImageId> = sink.placed.iter().map(|p| p.0).collect();
    sink.placed.clear();
    set.update(&f2.slots, &f2.models, &h2, pal);
    drain(&mut set, &mut sink, now);
    assert!(!sink.placed.is_empty(), "the cpu line moved");
    assert!(
        sink.placed.iter().all(|p| before.contains(&p.0)),
        "replace in place by id"
    );
}

#[test]
fn a_flush_sends_one_image_and_the_next_waits_for_the_gap() {
    let h = hist(5);
    let f = fix(&h);
    let t0 = Instant::now();
    let mut set = ChartSet::new(t0, CELL, Duration::from_secs(1));
    set.update(&f.slots, &f.models, &h, palette(ThemeChoice::Dark));
    let mut sink = Rec::default();
    set.flush(&mut sink, t0).unwrap();
    set.flush(&mut sink, t0).unwrap();
    assert_eq!(sink.placed.len(), 1);
    assert_eq!(set.next_due(), Some(t0 + PLACE_GAP));
    set.flush(&mut sink, t0 + PLACE_GAP).unwrap();
    assert_eq!(sink.placed.len(), 2);
}

#[test]
fn after_a_clear_everything_is_pending_again() {
    let h = hist(5);
    let f = fix(&h);
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    set.update(&f.slots, &f.models, &h, palette(ThemeChoice::Dark));
    let mut sink = Rec::default();
    drain(&mut set, &mut sink, Instant::now());
    assert!(!set.pending() && set.next_due().is_none());
    set.forget();
    assert!(set.pending());
}

#[test]
fn a_new_theme_resends_because_the_card_colour_is_in_the_picture() {
    let h = hist(5);
    let f = fix(&h);
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    set.update(&f.slots, &f.models, &h, palette(ThemeChoice::Dark));
    let mut sink = Rec::default();
    drain(&mut set, &mut sink, Instant::now());
    set.update(&f.slots, &f.models, &h, palette(ThemeChoice::Light));
    assert!(set.pending());
}
