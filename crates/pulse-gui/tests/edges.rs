//! UI-001 / TC-037: the panel fills the whole surface. No outer-ring pixel may be anything but the
//! background, whatever the size or scale: an odd size and a fractional scale are where a panel
//! that rounds its rect down would leave an unpainted strip (a grey line at the window edge).

use pulse_core::History;
use pulse_core::fold::ThemeChoice;
use pulse_core::theme::palette;
use pulse_gui::offscreen::render_overview;

fn assert_ring_is_background(theme: ThemeChoice, size: (u32, u32), ppp: f32) {
    let img = render_overview(&[], &History::new(300), theme, size, ppp).expect("offscreen render");
    assert_eq!((img.width, img.height), size);
    let bg = palette(theme).bg;
    let want = [bg.0, bg.1, bg.2, 255];
    let (w, h) = (size.0 as usize, size.1 as usize);
    let stray: Vec<(usize, usize)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| x == 0 || y == 0 || x == w - 1 || y == h - 1)
        .filter(|&(x, y)| img.rgba[(y * w + x) * 4..][..4] != want)
        .take(5)
        .collect();
    assert!(
        stray.is_empty(),
        "{theme:?} {size:?}@{ppp}: edge pixels off background, e.g. {stray:?}"
    );
}

#[test]
fn panel_covers_every_edge_pixel() {
    for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
        for (size, ppp) in [((1280, 720), 1.0), ((1001, 677), 1.0), ((1001, 677), 1.5)] {
            assert_ring_is_background(theme, size, ppp);
        }
    }
}
