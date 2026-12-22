//! `pulse` with no subcommand: the egui window (front end A).

use crate::cli::Options;
use crate::exit::Exit;
use pulse_core::fold::FoldState;
use pulse_core::state::StateStore;

#[cfg(feature = "gui")]
pub fn run(opts: &Options, fold: FoldState, store: StateStore) -> Exit {
    let cfg = pulse_gui::Config {
        interval: opts.interval,
        fold,
        debug: opts.debug,
        read_only: opts.read_only,
        store,
    };
    match pulse_gui::run(cfg) {
        Ok(()) => Exit::Ok,
        Err(e @ pulse_gui::Error::Window(_)) => {
            eprintln!("pulse: {e}");
            Exit::NoWindow
        }
        Err(e) => {
            eprintln!("pulse: {e}");
            Exit::Internal
        }
    }
}

#[cfg(not(feature = "gui"))]
pub fn run(_opts: &Options, _fold: FoldState, _store: StateStore) -> Exit {
    eprintln!("pulse: cannot open the window: this build is terminal-only (use `pulse tui`)");
    Exit::NoWindow
}
