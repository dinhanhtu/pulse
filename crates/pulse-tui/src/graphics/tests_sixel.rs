use icy_sixel::SixelImage;

use super::sixel::{MAX_COLORS, SixelSink};
use super::*;

const BG: [u8; 3] = [28, 32, 39];

fn sink(passthrough: bool) -> SixelSink<Vec<u8>> {
    SixelSink::with_writer(Vec::new(), BG, passthrough, (0, 0))
}

fn rect(x: u16, y: u16, w: u16, h: u16) -> Rect {
    Rect { x, y, w, h }
}

fn solid(w: u32, h: u32, px: [u8; 4]) -> PixelBuf {
    PixelBuf {
        w,
        h,
        rgba: px.repeat((w * h) as usize),
    }
}

fn gradient(w: u32, h: u32) -> PixelBuf {
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            rgba.extend([(x * 4) as u8, (y * 4) as u8, ((x + y) * 2) as u8, 255]);
        }
    }
    PixelBuf { w, h, rgba }
}

fn bytes(s: &SixelSink<Vec<u8>>) -> &[u8] {
    s.writer()
}

#[test]
fn output_is_a_cursor_move_then_one_dcs_sixel_string() {
    let mut s = sink(false);
    s.place(
        ImageId(1),
        rect(4, 2, 2, 1),
        &solid(16, 12, [200, 10, 10, 255]),
    )
    .unwrap();
    let t = String::from_utf8(bytes(&s).to_vec()).unwrap();
    assert!(t.starts_with("\x1b[3;5H\x1bP"), "{:?}", &t[..20]);
    assert!(t.ends_with("\x1b\\"));
    // icy_sixel writes P1=9 (square pixels) where CT-005 says P0; the raster attributes agree.
    assert!(t.contains("\x1bP9;1;0q\"1;1;16;12"), "{t:?}");
}

#[test]
fn transparent_pixels_are_composited_over_the_given_background() {
    let mut s = sink(false);
    s.place(ImageId(1), rect(0, 0, 1, 1), &solid(12, 12, [0, 0, 0, 0]))
        .unwrap();
    let t = String::from_utf8(bytes(&s).to_vec()).unwrap();
    let img = SixelImage::decode(t.split_once('H').unwrap().1.as_bytes()).unwrap();
    for px in img.pixels.chunks(4).take(12 * 12) {
        for c in 0..3 {
            assert!(px[c].abs_diff(BG[c]) <= 4, "{px:?} vs {BG:?}");
        }
        assert_eq!(px[3], 255);
    }
}

#[test]
fn the_palette_never_exceeds_the_limit() {
    let mut s = sink(false);
    s.place(ImageId(1), rect(0, 0, 8, 4), &gradient(64, 64))
        .unwrap();
    let t = String::from_utf8(bytes(&s).to_vec()).unwrap();
    let defs = t
        .split('#')
        .skip(1)
        .filter(|d| {
            d.split_once(";2;")
                .is_some_and(|(n, _)| n.bytes().all(|c| c.is_ascii_digit()))
        })
        .count();
    assert!(defs >= 8, "a gradient needs a real palette, got {defs}");
    assert!(defs <= usize::from(MAX_COLORS), "{defs} colours");
}

#[test]
fn passthrough_carries_the_cursor_move_inside_the_image_dcs() {
    let mut s = SixelSink::with_writer(Vec::new(), BG, true, (2, 1));
    s.place(ImageId(1), rect(0, 0, 2, 1), &solid(16, 12, [9, 9, 9, 255]))
        .unwrap();
    let t = String::from_utf8(bytes(&s).to_vec()).unwrap();
    // tmux puts its own cursor back after each passthrough string, so a move in a DCS of its
    // own would be undone before the picture is drawn.
    assert_eq!(t.matches("\x1bPtmux;").count(), 1);
    assert!(
        t.starts_with("\x1bPtmux;\x1b\x1b[2;3H\x1b\x1bP9;1;0q"),
        "{t:?}"
    );
}

#[test]
fn remove_paints_the_cells_of_the_image_with_the_background_and_forgets_it() {
    let mut s = sink(false);
    s.place(ImageId(3), rect(1, 1, 3, 2), &solid(24, 24, [1, 2, 3, 255]))
        .unwrap();
    let before = bytes(&s).len();
    s.remove(ImageId(3)).unwrap();
    let t = String::from_utf8(bytes(&s)[before..].to_vec()).unwrap();
    assert_eq!(t, "\x1b[48;2;28;32;39m\x1b[2;2H   \x1b[3;2H   \x1b[0m");
    let again = bytes(&s).len();
    s.remove(ImageId(3)).unwrap();
    assert_eq!(bytes(&s).len(), again, "an unknown id writes nothing");
}

#[test]
fn a_buffer_whose_length_disagrees_with_its_size_is_rejected() {
    let mut s = sink(false);
    let mut b = solid(4, 4, [0; 4]);
    b.rgba.pop();
    assert!(s.place(ImageId(1), rect(0, 0, 1, 1), &b).is_err());
}
