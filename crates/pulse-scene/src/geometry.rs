//! History + size + phase -> flattened outline in pixel coordinates (CT-002).
//!
//! The window is the series' capacity, spread over the full width, newest at the right edge.
//! `phase` scrolls the chart left by that share of one sample step, so a front end can slide
//! between 1 Hz samples without new data; the tail up to the edge holds the newest value.
//! When samples are denser than one per pixel only every n-th one is used.

use std::ops::Range;

use pulse_core::History;
use pulse_core::history::Series;

use crate::model::{ChartSpec, ScaleMode};
use crate::scale::ScaleState;
use crate::smooth::{hermite, pieces, tangent};

const TOLERANCE_PX: f32 = 0.25;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChartGeometry {
    /// Left to right, pixel coordinates, y down.
    pub outline: Vec<[f32; 2]>,
    pub baseline_y: f32,
    /// A gap in the history splits the outline; each range is drawn and filled on its own.
    pub segments: Vec<Range<usize>>,
    pub scale_max: f32,
}

pub fn chart_geometry(
    spec: &ChartSpec,
    hist: &History,
    size_px: (f32, f32),
    phase: f32,
    scale_state: &mut ScaleState,
) -> ChartGeometry {
    let mut g = ChartGeometry::default();
    chart_geometry_into(spec, hist, size_px, phase, scale_state, &mut g);
    g
}

/// Same, reusing the buffers of `out`: allocation-free once they have grown to size.
pub fn chart_geometry_into(
    spec: &ChartSpec,
    hist: &History,
    size_px: (f32, f32),
    phase: f32,
    scale_state: &mut ScaleState,
    out: &mut ChartGeometry,
) {
    let (w, h) = size_px;
    debug_assert!(w > 0.0 && h > 0.0, "chart size must be positive");
    debug_assert!((0.0..1.0).contains(&phase), "phase must be in 0..1");
    out.outline.clear();
    out.segments.clear();
    out.baseline_y = h;
    let series = hist.series(&spec.series);
    let (lo, hi) = match &spec.scale {
        ScaleMode::Fixed(r) => (r.start, r.end),
        ScaleMode::AutoRate => (0.0, scale_state.update(data_max(series))),
    };
    out.scale_max = hi;
    let n = series.len();
    if n == 0 || hi <= lo {
        return;
    }
    let step = w / (series.cap().max(2) - 1) as f32;
    let stride = ((1.0 / step).ceil() as usize).max(1);
    let kept = (n - 1) / stride + 1;
    let at = Samples {
        series,
        n,
        stride,
        kept,
        lo,
        hi,
        h,
    };
    let sp = step * stride as f32;
    let x_of = |k: usize| w - (kept - 1 - k) as f32 * sp - phase * step;
    let mut k = 0;
    while k < kept {
        if at.y(k).is_none() {
            k += 1;
            continue;
        }
        let end = (k..kept).find(|&j| at.y(j).is_none()).unwrap_or(kept);
        let first = out.outline.len();
        run(&at, k..end, &x_of, sp, w, phase > 0.0 && end == kept, out);
        if out.outline.len() > first {
            out.segments.push(first..out.outline.len());
        }
        k = end;
    }
}

fn data_max(s: &Series<f32>) -> f32 {
    s.iter()
        .filter_map(|e| e.value)
        .filter(|v| v.is_finite())
        .fold(0.0, f32::max)
}

/// The kept samples as pixel heights; a kept sample covers `stride` entries and is a gap when
/// any of them is, so a gap cannot hide between two kept samples.
struct Samples<'a> {
    series: &'a Series<f32>,
    n: usize,
    stride: usize,
    kept: usize,
    lo: f32,
    hi: f32,
    h: f32,
}

impl Samples<'_> {
    fn y(&self, k: usize) -> Option<f32> {
        let idx = self.n - 1 - (self.kept - 1 - k) * self.stride;
        let from = (idx + 1).saturating_sub(self.stride);
        let mut v = None;
        for i in from..=idx {
            v = self.series.get(i)?.value.filter(|v| v.is_finite());
            v?;
        }
        let v = v?.clamp(self.lo, self.hi);
        Some(self.h - (v - self.lo) / (self.hi - self.lo) * self.h)
    }
}

/// Flattens one gap-free run of kept samples `r` into `out.outline`, clipped to 0..=w.
fn run(
    at: &Samples,
    r: Range<usize>,
    x_of: &impl Fn(usize) -> f32,
    sp: f32,
    w: f32,
    hold: bool,
    out: &mut ChartGeometry,
) {
    let y = |k: usize| at.y(k).unwrap_or(at.h);
    let secant = |k: usize| (k > r.start).then(|| y(k) - y(k - 1));
    let slope = |k: usize| {
        let right = (k + 1 < r.end).then(|| y(k + 1) - y(k));
        // The newest sample of a scrolled chart is followed by a flat hold: end level there.
        let right = if hold && k + 1 == r.end {
            Some(0.0)
        } else {
            right
        };
        tangent(secant(k), right)
    };
    let last = r.end - 1;
    if r.len() == 1 && (0.0..=w).contains(&x_of(last)) {
        out.outline.push([x_of(last), y(last)]);
    }
    let mut started = false;
    for j in r.start..last {
        let (x0, y0, y1, m0, m1) = (x_of(j), y(j), y(j + 1), slope(j), slope(j + 1));
        let (t0, t1) = (((0.0 - x0) / sp).max(0.0), ((w - x0) / sp).min(1.0));
        if t1 <= t0 {
            continue;
        }
        let k = pieces(
            y0,
            y1,
            m0,
            m1,
            TOLERANCE_PX,
            (2.0 * sp * (t1 - t0)) as usize,
        );
        if !started {
            out.outline
                .push([x0 + t0 * sp, hermite(y0, y1, m0, m1, t0)]);
            started = true;
        }
        for q in 1..=k {
            let t = t0 + (t1 - t0) * q as f32 / k as f32;
            out.outline.push([x0 + t * sp, hermite(y0, y1, m0, m1, t)]);
        }
    }
    if hold && x_of(last) < w {
        out.outline.push([w, y(last)]);
    }
}
