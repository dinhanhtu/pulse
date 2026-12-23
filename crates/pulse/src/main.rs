//! `pulse` and `pulse tui`: one binary, two front ends (CT-004).

mod cli;
mod driver_cache;
mod exit;
#[cfg(feature = "explain")]
mod explain;
mod session;
mod status;
mod tui;
mod window;

use std::io::IsTerminal;
use std::process::ExitCode;

use cli::Mode;
use exit::Exit;

fn main() -> ExitCode {
    run().into()
}

fn run() -> Exit {
    let (mode, opts) = match cli::parse(std::env::args_os()) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    // No window, no terminal check, no saved state: it samples, asks, and exits.
    #[cfg(feature = "explain")]
    if let Mode::Explain(args) = &mode {
        return explain::run(args);
    }
    if let Mode::Status(args) = &mode {
        return status::run(args, &opts);
    }
    // Checked before anything is read or drawn, so a pipe never receives an escape sequence.
    if matches!(mode, Mode::Tui { .. }) && !std::io::stdout().is_terminal() {
        eprintln!("pulse tui needs a terminal: stdout is not a tty (use `pulse` for the window)");
        return Exit::NotTty;
    }
    if matches!(mode, Mode::Window) {
        driver_cache::reexec_with_caches_off();
    }
    let store = session::store(
        &opts,
        std::env::var("XDG_STATE_HOME").ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    );
    let (fold, notice) = session::initial_fold(&store, &opts);
    if let Some(n) = notice.filter(|_| opts.debug) {
        pulse_core::debug::emit("state", &[("notice", &n)]);
    }
    match mode {
        Mode::Window => window::run(&opts, fold, store),
        Mode::Tui { graphics } => tui::run(&opts, fold, store, graphics),
        Mode::Status(_) => unreachable!("returned before any state is read"),
        #[cfg(feature = "explain")]
        Mode::Explain(_) => unreachable!("returned before any state is read"),
    }
}
