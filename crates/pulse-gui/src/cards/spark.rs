//! One soft sparkline: geometry from the scene, mesh from `chart_mesh`, clipped to its own box.

use eframe::egui::{Color32, Painter, Rect, Shape, epaint::Mesh};
use pulse_core::History;
use pulse_core::theme::Palette;
use pulse_scene::geometry::{ChartGeometry, chart_geometry_into};
use pulse_scene::model::ChartSpec;
use pulse_scene::scale::ScaleState;

use crate::chart_mesh::{self, FEATHER};

/// What every chart of one card shares for a frame.
pub struct Draw<'a> {
    pub hist: &'a History,
    pub pal: &'a Palette,
    pub ppp: f32,
    pub phase: f32,
}

/// The geometry buffer is reused by every chart so a frame allocates no outlines.
#[derive(Default)]
pub struct Sparks {
    geo: ChartGeometry,
}

impl Sparks {
    pub fn paint(
        &mut self,
        d: &Draw,
        p: &Painter,
        rect: Rect,
        spec: &ChartSpec,
        scale: &mut ScaleState,
        colour: Color32,
    ) {
        let size = (rect.width() * d.ppp, rect.height() * d.ppp);
        chart_geometry_into(spec, d.hist, size, d.phase, scale, &mut self.geo);
        let mut mesh = Mesh::default();
        chart_mesh::build_into(&mut mesh, &self.geo, rect.min, d.ppp, colour);
        p.with_clip_rect(rect.expand(FEATHER))
            .add(Shape::mesh(mesh));
    }
}
