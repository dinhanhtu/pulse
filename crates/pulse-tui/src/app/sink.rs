//! The two emitters behind one type, chosen once from the detected protocol.

use std::io;
use std::io::Stdout;

use crate::graphics::kitty::KittySink;
use crate::graphics::sixel::SixelSink;
use crate::graphics::{Env, ImageId, ImageSink, PixelBuf, Protocol, Rect};

pub enum Sink {
    Kitty(KittySink<Stdout>),
    Sixel(SixelSink<Stdout>),
}

impl Sink {
    /// `card` is what a sixel is composited over, since sixel has no alpha.
    pub fn new(proto: Protocol, env: &Env, passthrough: bool, card: [u8; 3]) -> Self {
        let out = io::stdout();
        match proto {
            Protocol::Kitty => {
                Sink::Kitty(KittySink::with_writer(out, passthrough, env.pane_origin))
            }
            Protocol::Sixel => Sink::Sixel(SixelSink::with_writer(
                out,
                card,
                passthrough,
                env.pane_origin,
            )),
        }
    }
}

impl ImageSink for Sink {
    fn place(&mut self, id: ImageId, rect: Rect, buf: &PixelBuf) -> io::Result<()> {
        match self {
            Sink::Kitty(s) => s.place(id, rect, buf),
            Sink::Sixel(s) => s.place(id, rect, buf),
        }
    }

    fn remove(&mut self, id: ImageId) -> io::Result<()> {
        match self {
            Sink::Kitty(s) => s.remove(id),
            Sink::Sixel(s) => s.remove(id),
        }
    }

    fn remove_all(&mut self) -> io::Result<()> {
        match self {
            Sink::Kitty(s) => s.remove_all(),
            Sink::Sixel(s) => s.remove_all(),
        }
    }
}
