//! TC-038 / EC9: the same 480x360 logical overview at display scales 1.0, 1.5 and 2.0 is drawn at
//! the native resolution of each (not scaled up from one), and the layout keeps its proportions.
//! `PULSE_SCALES_OUT=<dir>` also writes the three PNGs for a look.

use pulse_core::fold::{FoldState, ThemeChoice};
use pulse_core::theme::palette;
use pulse_core::*;
use pulse_gui::offscreen::{image::Image, render_overview};
use pulse_scene::cards::cards;

const LOGICAL: (u32, u32) = (480, 360);

fn render(ppp: f32) -> Image {
    let mut hist = History::new(300);
    let mut last = Snapshot::default();
    for i in 0..300 {
        let t = i as f32 * 0.21;
        last = Snapshot {
            seq: i as u64 + 1,
            cpu: CpuSample {
                total_pct: 40.0 + 30.0 * t.sin(),
                per_core: vec![CoreSample::default(); 8],
                fresh: true,
            },
            nets: vec![NetSample {
                iface: "wlan0".into(),
                rx_bps: 2.5e5 * (1.3 + f64::from(t).sin()),
                up: true,
                fresh: true,
                ..Default::default()
            }],
            ..Snapshot::default()
        };
        hist.push_cycle(&last, false);
    }
    let models = cards(&last, &hist, &FoldState::default());
    let size = (
        (LOGICAL.0 as f32 * ppp).round() as u32,
        (LOGICAL.1 as f32 * ppp).round() as u32,
    );
    let img =
        render_overview(&models, &hist, ThemeChoice::Dark, size, ppp).expect("offscreen render");
    if let Some(dir) = std::env::var_os("PULSE_SCALES_OUT") {
        img.write_png(&std::path::Path::new(&dir).join(format!("scale-{ppp}.png")))
            .unwrap();
    }
    img
}

/// Bounding box (x0, y0, x1, y1) of everything that is not the background colour.
fn content_box(img: &Image) -> (usize, usize, usize, usize) {
    let bg = palette(ThemeChoice::Dark).bg;
    let (w, h) = (img.width as usize, img.height as usize);
    let mut b = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img.rgba[(y * w + x) * 4..][..3] != [bg.0, bg.1, bg.2] {
                b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            }
        }
    }
    b
}

#[test]
fn each_scale_has_its_own_pixel_size_and_the_layout_scales_with_it() {
    let base = render(1.0);
    let (x0, y0, x1, y1) = content_box(&base);
    for ppp in [1.5_f32, 2.0] {
        let img = render(ppp);
        assert_eq!(img.width, (LOGICAL.0 as f32 * ppp).round() as u32);
        let (a, b, c, d) = content_box(&img);
        let near =
            |got: usize, want: usize| got.abs_diff((want as f32 * ppp).round() as usize) <= 3;
        assert!(
            near(a, x0) && near(b, y0) && near(c, x1) && near(d, y1),
            "{ppp}: content box {:?} vs 1.0 {:?} x{ppp}",
            (a, b, c, d),
            (x0, y0, x1, y1)
        );
    }
}

#[test]
fn a_double_scale_frame_is_drawn_at_native_resolution_not_enlarged() {
    let (one, two) = (render(1.0), render(2.0));
    let (w1, w2) = (one.width as usize, two.width as usize);
    let mut differing = 0usize;
    for y in 0..two.height as usize {
        for x in 0..w2 {
            let a = &one.rgba[((y / 2) * w1 + x / 2) * 4..][..3];
            let b = &two.rgba[(y * w2 + x) * 4..][..3];
            if a.iter().zip(b).any(|(p, q)| p.abs_diff(*q) > 8) {
                differing += 1;
            }
        }
    }
    let share = differing as f64 / (two.width * two.height) as f64;
    // Text and chart edges are re-rasterised at 2x: an enlarged copy would leave almost nothing different.
    assert!(
        share > 0.01,
        "only {:.3} % of pixels differ from a 2x pixel copy",
        share * 100.0
    );
}
