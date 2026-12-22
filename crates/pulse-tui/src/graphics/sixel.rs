//! Sixel emitter (CT-005) for terminals such as foot: no alpha, at most 256 colours.

use std::collections::HashMap;
use std::io::{self, ErrorKind, Stdout, Write};

use icy_sixel::{EncodeOptions, SixelImage};

use super::tmux::{cup, push};
use super::{ImageId, ImageSink, PixelBuf, Rect};

pub const MAX_COLORS: u16 = 256;

pub struct SixelSink<W: Write = Stdout> {
    out: W,
    bg: [u8; 3],
    passthrough: bool,
    origin: (u16, u16),
    placed: HashMap<ImageId, Rect>,
}

impl SixelSink<Stdout> {
    /// `bg` is the colour that shows through any transparent pixel: the card colour.
    pub fn new(bg: [u8; 3], passthrough: bool) -> Self {
        Self::with_writer(io::stdout(), bg, passthrough, (0, 0))
    }
}

impl<W: Write> SixelSink<W> {
    pub fn with_writer(out: W, bg: [u8; 3], passthrough: bool, origin: (u16, u16)) -> Self {
        Self {
            out,
            bg,
            passthrough,
            origin,
            placed: HashMap::new(),
        }
    }

    pub fn writer(&self) -> &W {
        &self.out
    }

    /// Sixel carries no alpha, so every pixel becomes opaque over `bg` first.
    fn flatten(&self, rgba: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(rgba.len());
        for p in rgba.as_chunks::<4>().0 {
            let a = u32::from(p[3]);
            for (&src, &bg) in p.iter().zip(&self.bg) {
                out.push(((u32::from(src) * a + u32::from(bg) * (255 - a) + 127) / 255) as u8);
            }
            out.push(255);
        }
        out
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.out.write_all(bytes)?;
        self.out.flush()
    }
}

impl<W: Write> ImageSink for SixelSink<W> {
    fn place(&mut self, id: ImageId, rect: Rect, buf: &PixelBuf) -> io::Result<()> {
        let (w, h) = (buf.w as usize, buf.h as usize);
        if buf.rgba.len() != w * h * 4 {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "pixel buffer length does not match its size",
            ));
        }
        let opts = EncodeOptions {
            max_colors: MAX_COLORS,
            ..EncodeOptions::default()
        };
        let sixel = SixelImage::from_rgba(self.flatten(&buf.rgba), w, h)
            .encode_with(&opts)
            .map_err(|e| io::Error::new(ErrorKind::InvalidData, e.to_string()))?;
        // One string: tmux puts its own cursor back after each passthrough string.
        let mut seq = cup(rect.x, rect.y, self.origin);
        seq.extend_from_slice(sixel.as_bytes());
        let mut out = Vec::with_capacity(seq.len() + 16);
        push(&mut out, self.passthrough, &seq);
        self.write_all(&out)?;
        self.placed.insert(id, rect);
        Ok(())
    }

    // A sixel cannot be deleted, only painted over: blank the cells it covered.
    fn remove(&mut self, id: ImageId) -> io::Result<()> {
        let Some(r) = self.placed.remove(&id) else {
            return Ok(());
        };
        let [br, bg, bb] = self.bg;
        let mut out = format!("\x1b[48;2;{br};{bg};{bb}m").into_bytes();
        for row in 0..r.h {
            out.extend(cup(r.x, r.y + row, self.origin));
            out.extend(std::iter::repeat_n(b' ', usize::from(r.w)));
        }
        out.extend_from_slice(b"\x1b[0m");
        self.write_all(&out)
    }

    // The caller clears the screen, which erases sixels too.
    fn remove_all(&mut self) -> io::Result<()> {
        self.placed.clear();
        Ok(())
    }
}
