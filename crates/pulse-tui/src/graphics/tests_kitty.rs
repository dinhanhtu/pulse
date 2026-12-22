use std::io::ErrorKind;

use super::kitty::{CHUNK, KittySink, base64};
use super::*;

fn buf(w: u32, h: u32) -> PixelBuf {
    PixelBuf {
        w,
        h,
        rgba: (0..w * h * 4).map(|i| (i % 251) as u8).collect(),
    }
}

fn rect(x: u16, y: u16, w: u16, h: u16) -> Rect {
    Rect { x, y, w, h }
}

fn sink(passthrough: bool, origin: (u16, u16)) -> KittySink<Vec<u8>> {
    KittySink::with_writer(Vec::new(), passthrough, origin)
}

fn text(s: &KittySink<Vec<u8>>) -> String {
    String::from_utf8(out(s).to_vec()).expect("ascii")
}

fn out(s: &KittySink<Vec<u8>>) -> &[u8] {
    s.writer()
}

#[test]
fn base64_matches_the_rfc_vectors() {
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"M"), "TQ==");
    assert_eq!(base64(b"Ma"), "TWE=");
    assert_eq!(base64(b"Man"), "TWFu");
    assert_eq!(base64(b"foobar"), "Zm9vYmFy");
}

#[test]
fn one_chunk_image_has_the_exact_golden_header() {
    let mut s = sink(false, (0, 0));
    let b = buf(16, 16);
    s.place(ImageId(7), rect(4, 2, 2, 1), &b).unwrap();
    let want = format!(
        "\x1b[3;5H\x1b_Ga=T,f=32,s=16,v=16,i=7,c=2,r=1,q=2,m=0;{}\x1b\\",
        base64(&b.rgba)
    );
    assert_eq!(text(&s), want);
}

#[test]
fn large_images_are_split_into_chunks_of_at_most_4096_bytes() {
    let mut s = sink(false, (0, 0));
    let b = buf(200, 80);
    s.place(ImageId(1), rect(0, 0, 20, 5), &b).unwrap();
    let t = text(&s);
    let seqs: Vec<&str> = t.split("\x1b\\").filter(|p| p.contains("\x1b_G")).collect();
    let expected = base64(&b.rgba).len().div_ceil(CHUNK);
    assert_eq!(seqs.len(), expected);
    assert!(expected > 2);
    let mut joined = String::new();
    for (i, q) in seqs.iter().enumerate() {
        let (head, payload) = q.split_once("\x1b_G").unwrap().1.split_once(';').unwrap();
        assert!(payload.len() <= CHUNK, "chunk {i} has {}", payload.len());
        let last = i == seqs.len() - 1;
        assert!(head.ends_with(if last { "m=0" } else { "m=1" }), "{head}");
        assert_eq!(
            head.contains("a=T"),
            i == 0,
            "only the first chunk has keys"
        );
        joined.push_str(payload);
    }
    assert_eq!(joined, base64(&b.rgba));
}

#[test]
fn replacing_an_image_resends_the_same_id_without_a_delete() {
    let mut s = sink(false, (0, 0));
    let b = buf(8, 8);
    s.place(ImageId(5), rect(0, 0, 1, 1), &b).unwrap();
    s.place(ImageId(5), rect(0, 0, 1, 1), &b).unwrap();
    let t = text(&s);
    assert_eq!(t.matches("i=5,").count(), 2);
    assert!(!t.contains("a=d"));
}

#[test]
fn delete_by_id_and_delete_all_have_the_contract_bytes() {
    let mut s = sink(false, (0, 0));
    s.remove(ImageId(9)).unwrap();
    s.remove_all().unwrap();
    assert_eq!(text(&s), "\x1b_Ga=d,d=i,i=9\x1b\\\x1b_Ga=d,d=a\x1b\\");
}

#[test]
fn passthrough_wraps_every_sequence_and_offsets_by_the_pane_origin() {
    let b = buf(200, 80);
    let mut plain = sink(false, (0, 0));
    plain.place(ImageId(2), rect(10, 4, 20, 5), &b).unwrap();
    let mut wrapped = sink(true, (3, 1));
    wrapped.place(ImageId(2), rect(10, 4, 20, 5), &b).unwrap();
    let t = text(&wrapped);
    let wrapped_seqs = t.matches("\x1bPtmux;").count();
    // Every image chunk ends in a doubled ESC and the real ST; the cursor move rides in the first.
    let image_chunks = t.matches("\x1b\x1b\\\x1b\\").count();
    assert_eq!(wrapped_seqs, image_chunks);
    assert_eq!(image_chunks, text(&plain).matches("\x1b_G").count());
    let un: String = t
        .split("\x1bPtmux;")
        .skip(1)
        .map(|p| {
            p.strip_suffix("\x1b\\")
                .expect("DCS terminator")
                .replace("\x1b\x1b", "\x1b")
        })
        .collect();
    // The image appears where the cursor is when its last chunk arrives, and tmux puts its own
    // cursor back after every passthrough string, so the move rides in the last one.
    let (before, last) = un.rsplit_once("\x1b[6;14H").expect("cursor move");
    assert!(last.starts_with("\x1b_Gm=0;"), "{}", &last[..20]);
    assert!(!before.contains("\x1b["), "no earlier cursor move");
    let plain = text(&plain);
    assert_eq!(format!("{before}{last}"), plain.split_once('H').unwrap().1);
}

#[test]
fn a_buffer_whose_length_disagrees_with_its_size_is_rejected() {
    let mut s = sink(false, (0, 0));
    let mut b = buf(4, 4);
    b.rgba.pop();
    let e = s.place(ImageId(1), rect(0, 0, 1, 1), &b).unwrap_err();
    assert_eq!(e.kind(), ErrorKind::InvalidInput);
    assert!(out(&s).is_empty());
}
