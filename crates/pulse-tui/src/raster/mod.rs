//! Chart rasteriser (CT-002 geometry in, opaque RGBA out) for terminals that show images.

use pulse_scene::Rgba;
use pulse_scene::geometry::ChartGeometry;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap,
    Point, Shader, SpreadMode, Stroke, Transform,
};

use crate::graphics::PixelBuf;

const FILL_ALPHA: u8 = 110;
const STROKE_PX: f32 = 2.0;

fn color(c: Rgba, alpha: u8) -> Color {
    Color::from_rgba8(c.0, c.1, c.2, alpha)
}

/// The card colour fills the whole pixmap first, so the result has no transparency:
/// sixel cannot carry alpha and kitty then needs no guess about what is behind the image.
pub fn render(geom: &ChartGeometry, w: u32, h: u32, accent: Rgba, card: Rgba) -> PixelBuf {
    let Some(mut pix) = Pixmap::new(w, h) else {
        return PixelBuf {
            w: 0,
            h: 0,
            rgba: Vec::new(),
        };
    };
    pix.fill(color(card, 255));
    let fade = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, geom.baseline_y.max(1.0)),
        vec![
            GradientStop::new(0.0, color(accent, FILL_ALPHA)),
            GradientStop::new(1.0, color(accent, 0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    );
    let fill = Paint {
        anti_alias: true,
        shader: fade.unwrap_or(Shader::SolidColor(color(accent, 0))),
        ..Paint::default()
    };
    let ink = Paint {
        anti_alias: true,
        shader: Shader::SolidColor(color(accent, 255)),
        ..Paint::default()
    };
    let stroke = Stroke {
        width: STROKE_PX,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    for seg in &geom.segments {
        let pts = &geom.outline[seg.clone()];
        let (Some(first), Some(last)) = (pts.first(), pts.last()) else {
            continue;
        };
        if pts.len() < 2 {
            continue;
        }
        let mut line = PathBuilder::new();
        line.move_to(first[0], first[1]);
        for p in &pts[1..] {
            line.line_to(p[0], p[1]);
        }
        let Some(line) = line.finish() else { continue };
        let mut area = PathBuilder::new();
        area.move_to(first[0], geom.baseline_y);
        for p in pts {
            area.line_to(p[0], p[1]);
        }
        area.line_to(last[0], geom.baseline_y);
        area.close();
        if let Some(area) = area.finish() {
            pix.fill_path(&area, &fill, FillRule::Winding, Transform::identity(), None);
        }
        pix.stroke_path(&line, &ink, &stroke, Transform::identity(), None);
    }
    PixelBuf {
        w,
        h,
        rgba: pix.take(),
    }
}

#[cfg(test)]
mod tests;
