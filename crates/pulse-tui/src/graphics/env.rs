//! Reading the process environment for detection: tty-ness, tmux, cell pixel size.

use super::{Env, tmux};

impl Env {
    pub fn from_process() -> Env {
        use rustix::termios::{isatty, tcgetwinsize};
        let out = rustix::stdio::stdout();
        let in_tmux = std::env::var_os("TMUX").is_some_and(|v| !v.is_empty());
        let cell_px = tcgetwinsize(out).ok().and_then(|w| {
            let px = (
                w.ws_xpixel.checked_div(w.ws_col)?,
                w.ws_ypixel.checked_div(w.ws_row)?,
            );
            (px.0 > 0 && px.1 > 0).then_some(px)
        });
        Env {
            is_tty: isatty(rustix::stdio::stdin()) && isatty(out),
            in_tmux,
            tmux_passthrough: in_tmux && tmux::read_passthrough(),
            cell_px,
            pane_origin: if in_tmux { tmux::read_origin() } else { (0, 0) },
        }
    }
}
