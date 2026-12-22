//! Which chart images need sending: a geometry hash per card, redrawn on the CT-005 1.2 schedule.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io;
use std::time::{Duration, Instant};

use pulse_core::History;
use pulse_scene::geometry::ChartGeometry;
use pulse_scene::geometry::chart_geometry_into;
use pulse_scene::model::CardModel;
use pulse_scene::scale::ScaleState;
use pulse_scene::{Palette, Rgba, Token};

use crate::graphics::{ImageId, ImageSink, Rect};
use crate::layout::Slot;
use crate::raster::render;

use super::cadence::{Cadence, Throttle};

struct Chart {
    scale: ScaleState,
    geom: ChartGeometry,
    hash: u64,
    sent: Option<u64>,
    live: bool,
    rect: Rect,
    accent: Rgba,
    card: Rgba,
}

pub struct ChartSet {
    charts: Vec<Chart>,
    throttle: Throttle,
    cadence: Cadence,
    view: Option<u64>,
    cell_px: (u16, u16),
    pub placed: u64,
}

impl ChartSet {
    pub fn new(now: Instant, cell_px: (u16, u16), interval: Duration) -> Self {
        Self {
            charts: Vec::new(),
            throttle: Throttle::new(now),
            cadence: Cadence::new(interval),
            view: None,
            cell_px,
            placed: 0,
        }
    }

    /// The loop calls this after each sample (`sampled`) and after any other change to the screen.
    /// The charts are redrawn on the schedule, and at once when the layout or colours changed.
    pub fn refresh(
        &mut self,
        slots: &[Slot],
        models: &[CardModel],
        hist: &History,
        pal: &Palette,
        sampled: bool,
    ) {
        let key = view_key(slots, models, pal);
        let scheduled = sampled && self.cadence.tick();
        if scheduled || self.view != Some(key) {
            if !scheduled {
                self.cadence.restart();
            }
            self.view = Some(key);
            self.update(slots, models, hist, pal);
        }
    }

    /// Recomputes every chart's geometry at pixel size and marks the ones whose picture changed.
    pub fn update(&mut self, slots: &[Slot], models: &[CardModel], hist: &History, pal: &Palette) {
        self.charts.truncate(slots.len());
        self.charts.resize_with(slots.len(), || Chart::new(pal));
        let cell = self.cell_px;
        for (i, (c, slot)) in self.charts.iter_mut().zip(slots).enumerate() {
            let Some(spec) = models.get(i).and_then(|m| m.chart.as_ref()) else {
                c.live = false;
                continue;
            };
            c.rect = slot.chart;
            let w = u32::from(slot.chart.w) * u32::from(cell.0);
            let h = u32::from(slot.chart.h) * u32::from(cell.1);
            let g = &mut c.geom;
            chart_geometry_into(spec, hist, (w as f32, h as f32), 0.0, &mut c.scale, g);
            c.accent = pal.get(models[i].accent);
            c.card = pal.get(Token::Card);
            c.hash = picture_hash(c, w, h);
            c.live = true;
        }
    }

    /// After the screen was cleared, nothing is on it any more.
    pub fn forget(&mut self) {
        for c in &mut self.charts {
            c.sent = None;
        }
    }

    pub fn pending(&self) -> bool {
        self.charts.iter().any(Chart::pending)
    }

    /// When the next pending image may go out, if any is waiting.
    pub fn next_due(&self) -> Option<Instant> {
        self.pending().then(|| self.throttle.next())
    }

    /// Sends at most one image, and only when the rate limit allows.
    pub fn flush<S: ImageSink>(&mut self, sink: &mut S, now: Instant) -> io::Result<()> {
        if !self.throttle.ready(now) {
            return Ok(());
        }
        let cell = self.cell_px;
        let Some((i, c)) = self
            .charts
            .iter_mut()
            .enumerate()
            .find(|(_, c)| c.pending())
        else {
            return Ok(());
        };
        let (w, h) = (
            u32::from(c.rect.w) * u32::from(cell.0),
            u32::from(c.rect.h) * u32::from(cell.1),
        );
        let img = render(&c.geom, w, h, c.accent, c.card);
        sink.place(ImageId(i as u32 + 1), c.rect, &img)?;
        c.sent = Some(c.hash);
        self.throttle.mark(now);
        self.placed += 1;
        Ok(())
    }
}

impl Chart {
    fn new(pal: &Palette) -> Self {
        let card = pal.get(Token::Card);
        Self {
            scale: ScaleState::default(),
            geom: ChartGeometry::default(),
            hash: 0,
            sent: None,
            live: false,
            rect: Rect::default(),
            accent: card,
            card,
        }
    }

    fn pending(&self) -> bool {
        self.live && self.sent != Some(self.hash)
    }
}

/// What a fold, resize or theme change alters: where the charts sit and in which colours.
fn view_key(slots: &[Slot], models: &[CardModel], pal: &Palette) -> u64 {
    let mut s = DefaultHasher::new();
    for (i, slot) in slots.iter().enumerate() {
        let m = models.get(i);
        let accent = m.map(|m| pal.get(m.accent)).map(|c| (c.0, c.1, c.2));
        (slot.chart, m.is_some_and(|m| m.chart.is_some()), accent).hash(&mut s);
    }
    let card = pal.get(Token::Card);
    (card.0, card.1, card.2).hash(&mut s);
    s.finish()
}

/// Everything that decides a pixel: the outline, its scale, the size and both colours.
fn picture_hash(c: &Chart, w: u32, h: u32) -> u64 {
    let mut s = DefaultHasher::new();
    for p in &c.geom.outline {
        p[0].to_bits().hash(&mut s);
        p[1].to_bits().hash(&mut s);
    }
    c.geom.baseline_y.to_bits().hash(&mut s);
    c.geom.scale_max.to_bits().hash(&mut s);
    c.geom.segments.hash(&mut s);
    (
        w, h, c.accent.0, c.accent.1, c.accent.2, c.card.0, c.card.1, c.card.2,
    )
        .hash(&mut s);
    s.finish()
}
