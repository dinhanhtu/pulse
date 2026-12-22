//! Anti-aliased area chart on a transparent pixmap, the thing the real terminal front end will draw.
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap,
    Point, Shader, SpreadMode, Stroke, Transform,
};

const ACCENT: (u8, u8, u8) = (90, 170, 255);

fn value(i: usize) -> f32 {
    let t = i as f32;
    (0.45 + 0.25 * (t * 0.07).sin() + 0.15 * (t * 0.31).sin()).clamp(0.02, 0.98)
}

/// Straight-alpha RGBA bytes, ready for the kitty protocol.
pub fn render_rgba(w: u32, h: u32) -> Vec<u8> {
    let mut pix = Pixmap::new(w, h).expect("non-zero size");
    let (wf, hf) = (w as f32, h as f32);
    let n = 120;
    let pt = |i: usize| {
        (
            wf * i as f32 / (n - 1) as f32,
            hf - 2.0 - value(i) * (hf - 8.0),
        )
    };
    let mut line = PathBuilder::new();
    for i in 0..n {
        let (x, y) = pt(i);
        if i == 0 {
            line.move_to(x, y)
        } else {
            line.line_to(x, y)
        }
    }
    let line = line.finish().expect("line path");
    let mut area = PathBuilder::new();
    area.move_to(0.0, hf);
    for i in 0..n {
        let (x, y) = pt(i);
        area.line_to(x, y);
    }
    area.line_to(wf, hf);
    area.close();
    let area = area.finish().expect("area path");

    let (r, g, b) = ACCENT;
    let stops = vec![
        GradientStop::new(0.0, Color::from_rgba8(r, g, b, 110)),
        GradientStop::new(1.0, Color::from_rgba8(r, g, b, 0)),
    ];
    let shader = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, hf),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    )
    .expect("gradient");
    let fill = Paint {
        anti_alias: true,
        shader,
        ..Paint::default()
    };
    pix.fill_path(&area, &fill, FillRule::Winding, Transform::identity(), None);

    let solid = Shader::SolidColor(Color::from_rgba8(r, g, b, 255));
    let stroke_paint = Paint {
        anti_alias: true,
        shader: solid,
        ..Paint::default()
    };
    let stroke = Stroke {
        width: 2.0,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pix.stroke_path(&line, &stroke_paint, &stroke, Transform::identity(), None);
    pix.take_demultiplied()
}

/// Sixel has no alpha, so flatten onto the terminal background guess first.
pub fn flatten(rgba: &[u8], bg: (u8, u8, u8)) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let a = u32::from(p[3]);
            let mix =
                |fg: u8, back: u8| ((u32::from(fg) * a + u32::from(back) * (255 - a)) / 255) as u8;
            [mix(p[0], bg.0), mix(p[1], bg.1), mix(p[2], bg.2), 255]
        })
        .collect()
}
