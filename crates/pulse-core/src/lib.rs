//! Toolkit-free core of pulse: sampling, history, process groups, actions, fold state, theme tokens.
//! No GUI, terminal or graphics crate may appear here (CA-1, checked by `cargo tree`).

pub mod actions;
pub mod clock;
pub mod debug;
pub mod diag;
pub mod fold;
pub mod history;
pub mod procs;
pub mod sampler;
pub mod snapshot;
pub mod state;
pub mod sysinfo;
pub mod theme;

pub use history::{Entry, History, Series, SeriesId};
pub use snapshot::*;
