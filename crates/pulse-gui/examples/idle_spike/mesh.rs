use eframe::egui::{Color32, Pos2, Rect, epaint::Mesh};

/// Soft area chart: alpha-gradient fill in vertical strips plus a feathered top edge, no MSAA.
pub fn area_mesh(rect: Rect, values: &[f32], shift: f32, accent: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    let dx = rect.width() / (values.len() as f32 - 2.0);
    let a = |alpha: u8| Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha);
    for (i, v) in values.iter().enumerate() {
        let x = (rect.left() + (i as f32 - shift) * dx).clamp(rect.left(), rect.right());
        let y = rect.bottom() - v * rect.height();
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(Pos2::new(x, y), a(90));
        mesh.colored_vertex(Pos2::new(x, rect.bottom()), a(0));
        mesh.colored_vertex(Pos2::new(x, y - 2.5), a(0));
        mesh.colored_vertex(Pos2::new(x, y - 0.75), a(255));
        mesh.colored_vertex(Pos2::new(x, y + 0.75), a(255));
        mesh.colored_vertex(Pos2::new(x, y + 2.5), a(0));
        if i > 0 {
            let q = base - 6;
            mesh.add_triangle(q, q + 1, base);
            mesh.add_triangle(q + 1, base, base + 1);
            for row in 0..3 {
                let (u, w) = (q + 2 + row, base + 2 + row);
                mesh.add_triangle(u, u + 1, w);
                mesh.add_triangle(u + 1, w, w + 1);
            }
        }
    }
    mesh
}

pub fn wave(i: u64) -> f32 {
    let t = i as f32;
    (0.45 + 0.25 * (t * 0.07).sin() + 0.15 * (t * 0.31).sin()).clamp(0.02, 0.98)
}
