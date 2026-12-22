//! CT-005 wire format (TC-024, TC-025, TC-031): golden bytes for the kitty and sixel emitters
//! and the tmux wrapper.

use icy_sixel::SixelImage;
use pulse_tui::graphics::kitty::{CHUNK, KittySink, base64};
use pulse_tui::graphics::sixel::SixelSink;
use pulse_tui::graphics::tmux;
use pulse_tui::graphics::{ImageId, ImageSink, PixelBuf, Rect};

fn pixels(w: u32, h: u32) -> PixelBuf {
    PixelBuf {
        w,
        h,
        rgba: (0..w * h * 4).map(|i| (i % 253) as u8).collect(),
    }
}

#[test]
fn kitty_chunks_are_at_most_4096_bytes_and_reassemble_to_the_image() {
    let img = pixels(200, 80);
    let mut s = KittySink::with_writer(Vec::new(), false, (0, 0));
    s.place(
        ImageId(3),
        Rect {
            x: 0,
            y: 0,
            w: 20,
            h: 5,
        },
        &img,
    )
    .unwrap();
    let out = String::from_utf8(s.writer().clone()).unwrap();
    let chunks: Vec<&str> = out
        .split("\x1b\\")
        .filter(|c| c.contains("\x1b_G"))
        .collect();
    let mut joined = String::new();
    for (i, c) in chunks.iter().enumerate() {
        let (head, data) = c[c.find("\x1b_G").unwrap()..].split_once(';').unwrap();
        assert!(data.len() <= CHUNK, "chunk {i}: {}", data.len());
        let more = if i + 1 == chunks.len() { "m=0" } else { "m=1" };
        assert!(head.ends_with(more), "{head}");
        joined.push_str(data);
    }
    assert!(chunks[0].contains("a=T,f=32,s=200,v=80,i=3,c=20,r=5,q=2"));
    assert!(chunks[1..].iter().all(|c| !c.contains("a=T")));
    assert_eq!(joined, base64(&img.rgba));
}

#[test]
fn in_tmux_the_cursor_move_travels_in_the_last_chunk_dcs_and_every_chunk_is_its_own_dcs() {
    let mut s = KittySink::with_writer(Vec::new(), true, (0, 0));
    s.place(
        ImageId(1),
        Rect {
            x: 0,
            y: 0,
            w: 20,
            h: 5,
        },
        &pixels(200, 80),
    )
    .unwrap();
    let out = s.writer();
    let n = out.windows(7).filter(|w| *w == b"\x1bPtmux;").count();
    let chunks = base64(&pixels(200, 80).rgba).len().div_ceil(CHUNK);
    assert_eq!(n, chunks, "one per chunk");
    // The image lands where the cursor is when its last chunk arrives, and tmux puts its own
    // cursor back after every passthrough string: the move must open the last DCS.
    let last = out.windows(7).rposition(|w| w == b"\x1bPtmux;").unwrap();
    assert!(
        out[last..].starts_with(b"\x1bPtmux;\x1b\x1b[1;1H\x1b\x1b_Gm=0;"),
        "{:?}",
        &out[last..last + 40]
    );
}

#[test]
fn tmux_wrapping_doubles_each_escape_between_dcs_start_and_end() {
    assert_eq!(
        tmux::wrap(b"\x1b_Ga\x1b\\"),
        b"\x1bPtmux;\x1b\x1b_Ga\x1b\x1b\\\x1b\\".to_vec()
    );
}

#[test]
fn a_sixel_is_one_dcs_string_with_raster_attributes_opaque_over_the_card_colour() {
    let bg = [28, 32, 39];
    let mut s = SixelSink::with_writer(Vec::new(), bg, false, (0, 0));
    let clear = PixelBuf {
        w: 16,
        h: 12,
        rgba: [255, 0, 0, 0].repeat(16 * 12),
    };
    s.place(
        ImageId(1),
        Rect {
            x: 0,
            y: 0,
            w: 2,
            h: 1,
        },
        &clear,
    )
    .unwrap();
    let out = s.writer();
    let start = out.windows(2).position(|w| w == b"\x1bP").unwrap();
    assert!(
        out[start..].starts_with(b"\x1bP9;1;0q\"1;1;16;12"),
        "raster attributes"
    );
    assert!(out.ends_with(b"\x1b\\"));
    let img = SixelImage::decode(&out[start..]).unwrap();
    assert_eq!((img.width, img.height), (16, 12));
    let near = |p: &[u8]| p[..3].iter().zip(bg).all(|(a, b)| a.abs_diff(b) <= 4);
    let got = &img.pixels[..4];
    assert!(
        img.pixels.chunks(4).all(near),
        "transparent pixels become the card colour, got {got:?}"
    );
}
