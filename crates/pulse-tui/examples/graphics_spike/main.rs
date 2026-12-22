//! Throwaway spike for INFRA-006: do kitty and sixel images draw, also through tmux?
//! usage: graphics_spike detect | draw [auto|kitty|sixel] [--hold SECS]
//! Exit codes: 0 ok, 2 no graphics protocol, 3 tmux passthrough is off.
mod chart;
mod term;

use std::io::Write;
use std::process::{Command, ExitCode};
use std::time::Duration;
use term::Protocol;

const W: u32 = 600;
const H: u32 = 160;

// `-A` is required: without it a value inherited from the session or global scope reads as empty.
fn tmux_passthrough_on() -> bool {
    Command::new("tmux")
        .args(["show-options", "-Apqv", "allow-passthrough"])
        .output()
        .map(|o| matches!(String::from_utf8_lossy(&o.stdout).trim(), "on" | "all"))
        .unwrap_or(false)
}

fn emit(proto: Protocol, in_tmux: bool) {
    let rgba = chart::render_rgba(W, H);
    let mut out = std::io::stdout().lock();
    match proto {
        Protocol::Kitty => {
            for chunk in term::kitty_chunks(&rgba, W, H) {
                let _ = write!(
                    out,
                    "{}",
                    if in_tmux {
                        term::wrap_tmux(&chunk)
                    } else {
                        chunk
                    }
                );
            }
        }
        Protocol::Sixel => {
            let flat = chart::flatten(&rgba, (24, 26, 31));
            let sixel = icy_sixel::SixelImage::from_rgba(flat, W as usize, H as usize)
                .encode()
                .expect("sixel encode");
            let _ = write!(
                out,
                "{}",
                if in_tmux {
                    term::wrap_tmux(&sixel)
                } else {
                    sixel
                }
            );
        }
        Protocol::None => {}
    }
    let _ = writeln!(out);
    let _ = out.flush();
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map_or("detect", String::as_str);
    let forced = args
        .get(1)
        .map(String::as_str)
        .filter(|a| !a.starts_with("--"));
    let hold = args
        .iter()
        .position(|a| a == "--hold")
        .and_then(|i| args.get(i + 1)?.parse::<u64>().ok())
        .unwrap_or(0);
    let in_tmux = std::env::var_os("TMUX").is_some();
    if in_tmux && !tmux_passthrough_on() {
        eprintln!("graphics: tmux blocks image passthrough. Fix: tmux set -g allow-passthrough on");
        return ExitCode::from(3);
    }
    crossterm::terminal::enable_raw_mode().expect("raw mode needs a tty");
    let rx = term::spawn_reader();
    let (found, took, raw) = term::detect(&rx, in_tmux);
    crossterm::terminal::disable_raw_mode().expect("restore tty");
    eprintln!(
        "detected={found:?} ms={:.0} in_tmux={in_tmux} reply={raw}",
        took.as_secs_f64() * 1000.0
    );
    if cmd == "detect" {
        return ExitCode::SUCCESS;
    }
    let proto = match forced {
        Some("kitty") => Protocol::Kitty,
        Some("sixel") => Protocol::Sixel,
        _ => found,
    };
    if proto == Protocol::None {
        eprintln!("graphics: no image protocol detected; pass kitty or sixel to force one");
        return ExitCode::from(2);
    }
    emit(proto, in_tmux);
    std::thread::sleep(Duration::from_secs(hold));
    ExitCode::SUCCESS
}
