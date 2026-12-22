//! The "Why slow?" card body: the one place its wording exists (FR-027). Both front ends draw
//! the rows this module produces and add no text of their own.

mod evidence;
mod model;
mod sentences;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_detail;

pub use model::{WhyModel, WhyRow, why_model, why_rows};
pub use sentences::{severity_word, title};

/// Findings the open card shows without scrolling (FR-019).
pub const SHOWN: usize = 3;
