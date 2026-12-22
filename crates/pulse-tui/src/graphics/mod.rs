//! Image output of the terminal front end (CT-005): which protocol the terminal speaks and the
//! sinks that put chart pixels on screen. Nothing here knows about cards or charts.

pub mod detect;
mod env;
pub mod kitty;
pub mod sixel;
pub mod tmux;

use std::fmt;
use std::io;

pub use detect::{Source, TermIo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Kitty,
    Sixel,
}

impl Protocol {
    pub fn name(self) -> &'static str {
        match self {
            Self::Kitty => "kitty",
            Self::Sixel => "sixel",
        }
    }
}

/// A rectangle in terminal cells, 0-based, relative to this terminal (or tmux pane).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ImageId(pub u32);

/// Straight RGBA, row-major, `w * h * 4` bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PixelBuf {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalCaps {
    pub graphics: Protocol,
    /// Pixels of one cell, width then height.
    pub cell_px: (u16, u16),
    pub in_tmux: bool,
    pub passthrough: bool,
}

/// What the process knows about its surroundings before it asks the terminal anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Env {
    pub is_tty: bool,
    pub in_tmux: bool,
    pub tmux_passthrough: bool,
    /// From the window-size ioctl; `None` when the terminal reports no pixel size.
    pub cell_px: Option<(u16, u16)>,
    /// Top-left of the tmux pane in the outer terminal, so images land inside the pane.
    pub pane_origin: (u16, u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Timeout,
    TmuxNoPassthrough,
    NotATty,
}

impl Reason {
    pub fn name(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::TmuxNoPassthrough => "tmux-no-passthrough",
            Self::NotATty => "not-a-tty",
        }
    }
}

/// Exit 3 of CT-004: nothing is drawn and `Display` is the message for stderr.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoGraphics {
    pub reason: Reason,
}

impl fmt::Display for NoGraphics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.reason {
            Reason::TmuxNoPassthrough => f.write_str(tmux::REFUSAL),
            Reason::NotATty => f.write_str("pulse tui: stdin or stdout is not a terminal"),
            Reason::Timeout => f.write_str(
                "pulse tui: no image protocol answered within 500 ms\n\
                 tried: kitty graphics query, then DA1 for sixel\n\
                 likely cause: SSH or Termius without graphics, the Linux console, or a terminal without images\n\
                 fix: run it in kitty, ghostty or wezterm (kitty graphics) or foot (sixel), \
                 or skip detection with `pulse tui --graphics kitty|sixel`",
            ),
        }
    }
}

impl std::error::Error for NoGraphics {}

/// Puts chart pixels on screen. The caller decides when: a sink never skips, scales or throttles.
pub trait ImageSink {
    /// `rgba` must be exactly `rect_cells` times the cell pixel size.
    fn place(&mut self, id: ImageId, rect_cells: Rect, rgba: &PixelBuf) -> io::Result<()>;
    fn remove(&mut self, id: ImageId) -> io::Result<()>;
    fn remove_all(&mut self) -> io::Result<()>;
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_detect;
#[cfg(test)]
mod tests_detect_tmux;
#[cfg(test)]
mod tests_kitty;
#[cfg(test)]
mod tests_sixel;
