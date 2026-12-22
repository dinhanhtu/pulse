//! Start-up state: where `ui.toml` lives and how the flags override what it holds.

use pulse_core::fold::FoldState;
use pulse_core::state::{StateStore, default_path};

use crate::cli::Options;

/// `--no-state` gives a store without a path: nothing is read and nothing is written.
pub fn store(o: &Options, xdg_state_home: Option<&str>, home: Option<&str>) -> StateStore {
    StateStore::new(if o.no_state {
        None
    } else {
        default_path(xdg_state_home, home)
    })
}

/// Saved fold state, with the command line winning for the settings it names.
/// Returns the notice to show when the saved file could not be used.
pub fn initial_fold(store: &StateStore, o: &Options) -> (FoldState, Option<String>) {
    let loaded = store.load();
    let mut fold = loaded.fold;
    if let Some(t) = o.theme {
        fold.theme = t;
    }
    fold.reduce_motion |= o.reduce_motion;
    (fold, loaded.notice)
}

#[cfg(test)]
mod tests;
