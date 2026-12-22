//! The one shared render model: cards, formatting, chart geometry, scale easing, process rows
//! and the key map. Both front ends translate it to pixels and define nothing of their own
//! (SC-009). No GUI, terminal or graphics crate may appear here (CA-1).

pub mod act;
pub mod cards;
pub mod detail;
pub mod format;
pub mod geometry;
pub mod keys;
pub mod model;
pub mod procrows;
pub mod scale;
pub mod scan;
pub mod smooth;
pub mod visible;
pub mod why;

// Both front ends take colours and fold state from here, so neither depends on core's layout.
pub use pulse_core::fold::{CardId, FoldState, ProcMode, SortKey, ThemeChoice};
pub use pulse_core::theme::{Palette, Rgba, Token, palette};
