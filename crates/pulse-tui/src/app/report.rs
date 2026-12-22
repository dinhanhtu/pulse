//! The `--debug` lines and the state save of the main loop, kept out of the loop itself.

use pulse_core::debug;
use pulse_core::fold::FoldState;
use pulse_core::state::StateStore;

use crate::Config;
use crate::graphics::{NoGraphics, TerminalCaps};

pub(super) fn report_refusal(e: &NoGraphics) {
    debug::emit(
        "detect",
        &[("result", &"refused"), ("reason", &e.reason.name())],
    );
}

pub(super) fn report_detection(cfg: &Config, caps: TerminalCaps) {
    let source = if cfg.forced.is_some() {
        "forced"
    } else {
        "probed"
    };
    let cell = format!("{}x{}", caps.cell_px.0, caps.cell_px.1);
    debug::emit(
        "detect",
        &[
            ("result", &"ok"),
            ("protocol", &caps.graphics.name()),
            ("source", &source),
            ("cell_px", &cell),
            ("tmux", &caps.in_tmux),
            ("passthrough", &caps.passthrough),
        ],
    );
}

/// Saves the layout when the user changed a setting; a failed write is only worth a line under
/// `--debug`, the screen keeps working (FR-037).
pub(super) fn persist(store: &mut StateStore, fold: &FoldState, debug: bool) {
    if let Err(e) = store.sync(fold)
        && debug
    {
        debug::emit("save-failed", &[("error", &e)]);
    }
}
