//! Terminal front end B: ratatui text plus pixel charts over kitty graphics or sixel.

pub mod app;
pub mod cards;
pub mod dialog;
pub mod graphics;
pub mod input;
pub mod layout;
pub mod procs;
pub mod raster;
pub mod status;
pub mod term;
pub mod ui;

use std::fmt;
use std::io;
use std::time::Duration;

use graphics::{NoGraphics, Protocol};
use pulse_core::fold::FoldState;
use pulse_core::sampler::SamplerError;
use pulse_core::state::StateStore;

pub use app::run;

pub struct Config {
    pub interval: Duration,
    pub fold: FoldState,
    /// `--read-only`: no process action can be asked for (FR-023).
    pub read_only: bool,
    /// `--graphics`: skip detection and use this protocol.
    pub forced: Option<Protocol>,
    pub debug: bool,
    /// Where the theme and the open cards are kept; a store without a path is `--no-state`.
    pub store: StateStore,
}

#[derive(Debug)]
pub enum Error {
    /// CT-004 exit 3: nothing was drawn.
    NoGraphics(NoGraphics),
    Io(io::Error),
    Sampler(SamplerError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoGraphics(e) => e.fmt(f),
            Error::Io(e) => write!(f, "terminal I/O failed: {e}"),
            Error::Sampler(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<NoGraphics> for Error {
    fn from(e: NoGraphics) -> Self {
        Error::NoGraphics(e)
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<SamplerError> for Error {
    fn from(e: SamplerError) -> Self {
        Error::Sampler(e)
    }
}
