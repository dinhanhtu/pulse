//! CT-005 1.2: charts redraw every `ceil(2 s / interval)`-th sample, text on every sample.

use std::time::{Duration, Instant};

use pulse_scene::cards::cards;
use pulse_scene::{FoldState, ThemeChoice, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as TuiRect;

use super::cadence::{Cadence, every};
use super::charts::ChartSet;
use super::tests::{CELL, Rec, drain, fix, hist, snap};
use crate::cards::paint;
use crate::layout::{CARD_H, Want, plan};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn the_period_is_two_seconds_in_samples_and_one_from_two_seconds_up() {
    let n = |m| every(ms(m));
    assert_eq!(
        [n(1000), n(1500), n(500), n(400), n(10), n(1900)],
        [2, 2, 4, 5, 200, 2]
    );
    assert_eq!([n(2000), n(2001), n(3000), n(60_000)], [1, 1, 1, 1]);
}

#[test]
fn the_first_sample_ticks_and_then_every_nth() {
    let run = |m| {
        let mut c = Cadence::new(ms(m));
        (0..9).map(|_| c.tick()).collect::<Vec<_>>()
    };
    let (t, f) = (true, false);
    assert_eq!(run(1000), [t, f, t, f, t, f, t, f, t]);
    assert_eq!(run(500), [t, f, f, f, t, f, f, f, t]);
    assert_eq!(run(3000), [t; 9]);
}

#[test]
fn a_restart_puts_the_next_scheduled_redraw_n_samples_later() {
    let mut c = Cadence::new(ms(1000));
    assert!(c.tick());
    c.restart();
    assert_eq!([c.tick(), c.tick(), c.tick()], [false, true, false]);
}

/// Placements made by one sample at second `t`.
fn second(set: &mut ChartSet, sink: &mut Rec, t: u64, sampled: bool) -> usize {
    let t0 = Instant::now();
    let h = hist(5 + t);
    let f = fix(&h);
    let before = sink.placed.len();
    set.refresh(&f.slots, &f.models, &h, palette(ThemeChoice::Dark), sampled);
    drain(set, sink, t0);
    sink.placed.len() - before
}

#[test]
fn charts_are_placed_at_t_0_2_4_and_not_at_1_3() {
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    let mut sink = Rec::default();
    let per: Vec<bool> = (0..5)
        .map(|t| second(&mut set, &mut sink, t, true) > 0)
        .collect();
    assert_eq!(per, [true, false, true, false, true]);
}

#[test]
fn the_first_draw_sends_every_chart() {
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    let mut sink = Rec::default();
    let n = second(&mut set, &mut sink, 0, true);
    assert_eq!(n, super::tests::charts(&fix(&hist(5))));
}

#[test]
fn text_changes_every_sample_while_the_images_wait() {
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    let mut sink = Rec::default();
    let pal = palette(ThemeChoice::Dark);
    let mut values = Vec::new();
    let mut placed = Vec::new();
    for t in 0..4u64 {
        let h = hist(5 + t);
        let models = cards(&snap(t), &h, &FoldState::default());
        let slots = plan(120, 40, &vec![CARD_H; models.len()], Want::default()).slots;
        let before = sink.placed.len();
        set.refresh(&slots, &models, &h, pal, true);
        drain(&mut set, &mut sink, Instant::now());
        placed.push(sink.placed.len() - before);
        let mut buf = Buffer::empty(TuiRect::new(0, 0, 120, 40));
        paint(&mut buf, &slots, &models, pal, true);
        let row: String = (0..40).map(|x| buf[(x, 1)].symbol().to_owned()).collect();
        values.push(row);
    }
    assert!(placed[0] > 0 && placed[1] == 0 && placed[2] > 0 && placed[3] == 0);
    assert!(
        values.windows(2).all(|w| w[0] != w[1]),
        "the cpu value moved on every sample: {values:?}"
    );
}

#[test]
fn a_layout_change_redraws_at_once_and_restarts_the_count() {
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    let mut sink = Rec::default();
    let h = hist(5);
    let pal = palette(ThemeChoice::Dark);
    let wide = fix(&h);
    set.refresh(&wide.slots, &wide.models, &h, pal, true);
    drain(&mut set, &mut sink, Instant::now());
    sink.placed.clear();
    let narrow = plan(100, 40, &vec![CARD_H; wide.models.len()], Want::default()).slots;
    set.refresh(&narrow, &wide.models, &h, pal, false);
    assert!(set.pending(), "a resize or fold change does not wait");
    drain(&mut set, &mut sink, Instant::now());
    let at_once = sink.placed.len();
    let later: Vec<usize> = (1..=3)
        .map(|t| {
            let h = hist(5 + t);
            let models = cards(&snap(t), &h, &FoldState::default());
            let before = sink.placed.len();
            set.refresh(&narrow, &models, &h, pal, true);
            drain(&mut set, &mut sink, Instant::now());
            sink.placed.len() - before
        })
        .collect();
    assert!(at_once > 0);
    assert_eq!(
        later.iter().map(|n| *n > 0).collect::<Vec<_>>(),
        [false, true, false]
    );
}

#[test]
fn a_theme_change_redraws_at_once_even_between_scheduled_redraws() {
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    let mut sink = Rec::default();
    let h = hist(5);
    let f = fix(&h);
    set.refresh(&f.slots, &f.models, &h, palette(ThemeChoice::Dark), true);
    drain(&mut set, &mut sink, Instant::now());
    set.refresh(&f.slots, &f.models, &h, palette(ThemeChoice::Light), false);
    assert!(set.pending());
}

#[test]
fn a_fresh_set_after_a_resize_draws_without_waiting_for_a_sample() {
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(1));
    let h = hist(5);
    let f = fix(&h);
    set.refresh(&f.slots, &f.models, &h, palette(ThemeChoice::Dark), false);
    assert!(set.pending());
}

#[test]
fn from_two_seconds_up_every_sample_redraws() {
    let mut set = ChartSet::new(Instant::now(), CELL, Duration::from_secs(3));
    let mut sink = Rec::default();
    let per: Vec<bool> = (0..3)
        .map(|t| second(&mut set, &mut sink, t, true) > 0)
        .collect();
    assert_eq!(per, [true, true, true]);
}
