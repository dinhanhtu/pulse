//! Anti-aliased area chart as an egui mesh: no MSAA, so the soft edge is a feathered strip and the
//! fill is an alpha gradient (UI-002). Geometry arrives in physical pixels from `pulse-scene`.

use eframe::egui::{Color32, Pos2, epaint::Mesh};
use pulse_scene::geometry::ChartGeometry;

#[cfg(test)]
mod tests;

/// Fill opacity at the line; it fades to nothing at the baseline.
pub const FILL_ALPHA: u8 = 90;
/// Half-width of the opaque core of the line, in points.
const CORE: f32 = 0.75;
/// Distance at which the line's soft edge reaches zero alpha, in points.
pub const FEATHER: f32 = 2.5;

const ROWS: u32 = 6;

/// Rebuilds `mesh` for one chart whose top-left corner is `origin` (points).
pub fn build_into(mesh: &mut Mesh, geo: &ChartGeometry, origin: Pos2, ppp: f32, accent: Color32) {
    mesh.clear();
    let alpha = |a: u8| Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), a);
    let at = |p: [f32; 2]| Pos2::new(origin.x + p[0] / ppp, origin.y + p[1] / ppp);
    let base_y = origin.y + geo.baseline_y / ppp;
    for seg in &geo.segments {
        if seg.len() < 2 {
            continue;
        }
        for (k, p) in geo.outline[seg.clone()].iter().enumerate() {
            let top = at(*p);
            let base = mesh.vertices.len() as u32;
            mesh.colored_vertex(top, alpha(FILL_ALPHA));
            mesh.colored_vertex(Pos2::new(top.x, base_y), alpha(0));
            for (dy, a) in [(-FEATHER, 0), (-CORE, 255), (CORE, 255), (FEATHER, 0)] {
                mesh.colored_vertex(Pos2::new(top.x, top.y + dy), alpha(a));
            }
            if k > 0 {
                join(mesh, base - ROWS, base);
            }
        }
    }
}

/// Two triangles for the fill and six for the three rows of the edge between consecutive columns.
fn join(mesh: &mut Mesh, q: u32, b: u32) {
    mesh.add_triangle(q, q + 1, b);
    mesh.add_triangle(q + 1, b, b + 1);
    for row in 0..3 {
        let (u, w) = (q + 2 + row, b + 2 + row);
        mesh.add_triangle(u, u + 1, w);
        mesh.add_triangle(u + 1, w, w + 1);
    }
}
