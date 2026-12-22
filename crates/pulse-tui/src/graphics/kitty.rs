//! Kitty graphics emitter (CT-005): 4096-byte chunks, replace-in-place by id, delete by id.

use std::io::{self, ErrorKind, Stdout, Write};

use super::tmux::{cup, push};
use super::{ImageId, ImageSink, PixelBuf, Rect};

pub const CHUNK: usize = 4096;
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(data: &[u8]) -> String {
    let sextet = |n: u32, shift: u32| B64[(n >> shift & 63) as usize];
    let mut out = Vec::with_capacity(data.len().div_ceil(3) * 4);
    let (whole, rest) = data.as_chunks::<3>();
    for c in whole {
        let n = u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2]);
        out.extend_from_slice(&[sextet(n, 18), sextet(n, 12), sextet(n, 6), sextet(n, 0)]);
    }
    match *rest {
        [a] => {
            let n = u32::from(a) << 16;
            out.extend_from_slice(&[sextet(n, 18), sextet(n, 12), b'=', b'=']);
        }
        [a, b] => {
            let n = u32::from(a) << 16 | u32::from(b) << 8;
            out.extend_from_slice(&[sextet(n, 18), sextet(n, 12), sextet(n, 6), b'=']);
        }
        _ => {}
    }
    String::from_utf8(out).expect("the base64 alphabet is ASCII")
}

pub struct KittySink<W: Write = Stdout> {
    out: W,
    passthrough: bool,
    origin: (u16, u16),
}

impl KittySink<Stdout> {
    pub fn new(passthrough: bool) -> Self {
        Self::with_writer(io::stdout(), passthrough, (0, 0))
    }
}

impl<W: Write> KittySink<W> {
    pub fn with_writer(out: W, passthrough: bool, origin: (u16, u16)) -> Self {
        Self {
            out,
            passthrough,
            origin,
        }
    }

    pub fn writer(&self) -> &W {
        &self.out
    }

    fn flush_seqs(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.out.write_all(bytes)?;
        self.out.flush()
    }
}

impl<W: Write> ImageSink for KittySink<W> {
    // Re-sending an id replaces that image, so a changed chart needs no delete first.
    fn place(&mut self, id: ImageId, rect: Rect, buf: &PixelBuf) -> io::Result<()> {
        if buf.rgba.len() != buf.w as usize * buf.h as usize * 4 {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "pixel buffer length does not match its size",
            ));
        }
        let b64 = base64(&buf.rgba);
        let parts: Vec<&[u8]> = b64.as_bytes().chunks(CHUNK).collect();
        let mut out = Vec::with_capacity(b64.len() + parts.len() * 24 + 64);
        // The image appears where the cursor is when its last chunk arrives. Direct, that is
        // wherever the move before the first chunk left it; tmux puts its own cursor back after
        // every passthrough string, so there the move has to open the last one.
        let move_at = if self.passthrough { parts.len() - 1 } else { 0 };
        for (i, part) in parts.iter().enumerate() {
            let more = u8::from(i + 1 != parts.len());
            let mut seq = if i == move_at {
                cup(rect.x, rect.y, self.origin)
            } else {
                Vec::new()
            };
            if i == 0 {
                seq.extend(
                    format!(
                        "\x1b_Ga=T,f=32,s={},v={},i={},c={},r={},q=2,m={more};",
                        buf.w, buf.h, id.0, rect.w, rect.h
                    )
                    .into_bytes(),
                );
            } else {
                seq.extend(format!("\x1b_Gm={more};").into_bytes());
            }
            seq.extend_from_slice(part);
            seq.extend_from_slice(b"\x1b\\");
            push(&mut out, self.passthrough, &seq);
        }
        self.flush_seqs(&out)
    }

    fn remove(&mut self, id: ImageId) -> io::Result<()> {
        let mut out = Vec::new();
        push(
            &mut out,
            self.passthrough,
            format!("\x1b_Ga=d,d=i,i={}\x1b\\", id.0).as_bytes(),
        );
        self.flush_seqs(&out)
    }

    fn remove_all(&mut self) -> io::Result<()> {
        let mut out = Vec::new();
        push(&mut out, self.passthrough, b"\x1b_Ga=d,d=a\x1b\\");
        self.flush_seqs(&out)
    }
}
