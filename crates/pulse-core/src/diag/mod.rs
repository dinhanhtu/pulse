//! "Why is it slow": the readers, the rule engine and its findings (feature 002, PLS-WHY-CT-006).
//! Reads are bounded and unprivileged (FR-004); the engine is pure (FR-016).

pub mod avail;
pub mod cgroup_probe;
pub mod class;
pub mod engine;
pub mod finding;
pub mod hysteresis;
pub mod rank;
pub mod read;
pub mod rules;
#[cfg(test)]
mod testkit;
pub mod types;

pub use avail::{Avail, Roots, Source};
pub use engine::Diagnoser;
pub use finding::{CalmFacts, Diagnosis, Evidence, Finding, FindingKind, Severity};
pub use read::read_sample;
pub use types::*;
