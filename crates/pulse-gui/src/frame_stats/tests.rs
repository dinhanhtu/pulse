use std::time::{Duration, Instant};

use super::*;

fn feed(s: &mut FrameStats, start: Instant, gaps_ms: &[u64]) -> Instant {
    let mut t = start;
    s.tick(t);
    for g in gaps_ms {
        t += Duration::from_millis(*g);
        s.tick(t);
    }
    t
}

#[test]
fn intervals_inside_a_burst_are_recorded() {
    let mut s = FrameStats::default();
    feed(&mut s, Instant::now(), &[16, 17, 16, 33]);
    let r = s.report();
    assert_eq!(r.frames, 4);
    assert_eq!(r.dropped, 1, "33 ms is over one 16.7 ms frame");
    assert!((r.max_ms - 33.0).abs() < 0.5);
}

// Reactive loop: a quiet second between samples is idleness, not a slow frame.
#[test]
fn idle_gaps_are_not_frame_times() {
    let mut s = FrameStats::default();
    let t = feed(&mut s, Instant::now(), &[16, 16]);
    let t = feed(&mut s, t + Duration::from_millis(980), &[16, 16]);
    let r = s.report();
    assert_eq!(r.frames, 4);
    assert!(r.max_ms < 20.0, "{r:?}");
    assert!(t > Instant::now() - Duration::from_secs(5));
}

#[test]
fn p99_is_the_slow_tail() {
    let mut s = FrameStats::default();
    let mut gaps = vec![16; 98];
    gaps.extend([40, 40]);
    feed(&mut s, Instant::now(), &gaps);
    let r = s.report();
    assert!(r.p99_ms >= 39.0, "{r:?}");
    assert!(r.p50_ms < 17.0, "{r:?}");
}

#[test]
fn the_log_is_bounded() {
    let mut s = FrameStats::default();
    feed(&mut s, Instant::now(), &vec![16; CAP * 2]);
    assert_eq!(s.report().frames, CAP);
}

#[test]
fn empty_report_is_zero() {
    let r = FrameStats::default().report();
    assert_eq!((r.frames, r.dropped), (0, 0));
    assert_eq!(r.p99_ms, 0.0);
}

// TC-015: the frame count must include frames after long gaps, so a window that kept painting
// every second while hidden would show up even though no interval enters the burst statistics.
#[test]
fn every_tick_is_counted_even_after_idle_gaps() {
    let mut s = FrameStats::default();
    feed(&mut s, Instant::now(), &[1000, 1000, 1000]);
    assert_eq!(s.drawn(), 4);
    assert_eq!(
        s.report().frames,
        0,
        "idle gaps stay out of the frame-time statistics"
    );
}
