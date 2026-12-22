//! Raw RGBA frames, PNG round trip and the pixel diff used by golden tests.

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// Row-major, 4 bytes per pixel, straight alpha.
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Diff {
    pub pixels: usize,
    /// Pixels with any channel further than the tolerance from the reference.
    pub differing: usize,
    pub max_channel: u8,
}

impl Image {
    pub fn write_png(&self, path: &Path) -> Result<(), String> {
        let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut enc = png::Encoder::new(BufWriter::new(file), self.width, self.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&self.rgba).map_err(|e| e.to_string())
    }

    pub fn read_png(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut dec = png::Decoder::new(BufReader::new(file));
        dec.set_transformations(png::Transformations::EXPAND);
        let mut r = dec.read_info().map_err(|e| e.to_string())?;
        let mut buf = vec![0; r.output_buffer_size().ok_or("image too large")?];
        let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
        if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
            return Err(format!(
                "{}: expected 8-bit RGBA, got {:?}",
                path.display(),
                info.color_type
            ));
        }
        buf.truncate(info.buffer_size());
        Ok(Self {
            width: info.width,
            height: info.height,
            rgba: buf,
        })
    }

    /// Compares against `reference`; sizes must match.
    pub fn diff(&self, reference: &Image, tolerance: u8) -> Result<Diff, String> {
        if (self.width, self.height) != (reference.width, reference.height) {
            return Err(format!(
                "size {}x{} differs from reference {}x{}",
                self.width, self.height, reference.width, reference.height
            ));
        }
        let mut out = Diff {
            pixels: self.rgba.len() / 4,
            differing: 0,
            max_channel: 0,
        };
        for (a, b) in self
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .zip(reference.rgba.as_chunks::<4>().0)
        {
            let worst = a
                .iter()
                .zip(b)
                .map(|(x, y)| x.abs_diff(*y))
                .max()
                .unwrap_or(0);
            out.max_channel = out.max_channel.max(worst);
            out.differing += usize::from(worst > tolerance);
        }
        Ok(out)
    }
}
