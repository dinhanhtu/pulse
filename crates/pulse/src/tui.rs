//! `pulse tui`: the terminal front end B.

use crate::cli::{Graphics, Options};
use crate::exit::Exit;
use pulse_core::fold::FoldState;
use pulse_core::state::StateStore;

#[cfg(feature = "tui")]
pub fn run(opts: &Options, fold: FoldState, store: StateStore, graphics: Option<Graphics>) -> Exit {
    use pulse_tui::graphics::Protocol;
    let cfg = pulse_tui::Config {
        interval: opts.interval,
        fold,
        read_only: opts.read_only,
        forced: graphics.map(|g| match g {
            Graphics::Kitty => Protocol::Kitty,
            Graphics::Sixel => Protocol::Sixel,
        }),
        debug: opts.debug,
        store,
    };
    match pulse_tui::run(cfg) {
        Ok(()) => Exit::Ok,
        Err(e @ pulse_tui::Error::NoGraphics(_)) => {
            eprintln!("{e}");
            Exit::NoGraphics
        }
        Err(e) => {
            eprintln!("pulse: {e}");
            Exit::Internal
        }
    }
}

#[cfg(not(feature = "tui"))]
pub fn run(
    _opts: &Options,
    _fold: FoldState,
    _store: StateStore,
    _graphics: Option<Graphics>,
) -> Exit {
    eprintln!("pulse: this build has no terminal front end (use `pulse` for the window)");
    Exit::Internal
}
