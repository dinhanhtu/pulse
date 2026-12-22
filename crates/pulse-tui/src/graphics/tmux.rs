//! tmux passthrough (INT-002): wrap image sequences so tmux hands them to the outer terminal,
//! and read the two tmux facts the detection needs.

use std::process::Command;

pub const REFUSAL: &str = "pulse tui: tmux blocks image passthrough, so no image can be drawn\n\
fix: tmux set -g allow-passthrough on   (put it in ~/.tmux.conf to keep it)";

/// `ESC P tmux; <seq with every ESC doubled> ESC \`.
pub fn wrap(seq: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(seq.len() + 16);
    out.extend_from_slice(b"\x1bPtmux;");
    for &b in seq {
        if b == 0x1b {
            out.push(0x1b);
        }
        out.push(b);
    }
    out.extend_from_slice(b"\x1b\\");
    out
}

/// Output of `tmux show-options -Apqv allow-passthrough`.
pub fn passthrough_on(show_options: &str) -> bool {
    matches!(show_options.trim(), "on" | "all")
}

/// Output of `tmux display-message -p '#{pane_left} #{pane_top}'`.
pub fn parse_origin(display: &str) -> (u16, u16) {
    let mut it = display.split_whitespace().map(str::parse::<u16>);
    match (it.next(), it.next()) {
        (Some(Ok(x)), Some(Ok(y))) => (x, y),
        _ => (0, 0),
    }
}

/// `-A` is required: without it an inherited value reads as empty and passthrough looks off.
pub fn read_passthrough() -> bool {
    Command::new("tmux")
        .args(["show-options", "-Apqv", "allow-passthrough"])
        .output()
        .map(|o| passthrough_on(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or(false)
}

pub fn read_origin() -> (u16, u16) {
    Command::new("tmux")
        .args(["display-message", "-p", "#{pane_left} #{pane_top}"])
        .output()
        .map(|o| parse_origin(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or((0, 0))
}

/// Cursor move to a cell of this terminal; `origin` shifts it to the pane's place in the outer one.
pub fn cup(x: u16, y: u16, origin: (u16, u16)) -> Vec<u8> {
    format!(
        "\x1b[{};{}H",
        u32::from(y) + u32::from(origin.1) + 1,
        u32::from(x) + u32::from(origin.0) + 1
    )
    .into_bytes()
}

/// Appends `seq` to `out`, wrapped for tmux when passthrough is on.
pub fn push(out: &mut Vec<u8>, passthrough: bool, seq: &[u8]) {
    if passthrough {
        out.extend(wrap(seq));
    } else {
        out.extend_from_slice(seq);
    }
}
