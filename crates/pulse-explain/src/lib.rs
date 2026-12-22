//! `pulse explain`: a scrubbed prompt, one user-installed local runtime, one answer (CT-007).
//! No network code lives here; the runtime is the user's own program.

pub mod adapters;
pub mod capture;
pub mod class;
pub mod config;
#[cfg(test)]
mod fake;
pub mod hardcap;
pub mod input;
pub mod machine;
pub mod outcome;
pub mod prompt;
pub mod runner;
pub mod sanitize;
pub mod scrub;
pub mod spawn;
pub mod watchdog;

pub use input::{ExplainInput, Machine};
pub use prompt::prompt;
pub use scrub::scrub;
