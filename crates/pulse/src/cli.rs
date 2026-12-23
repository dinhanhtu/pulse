//! The command line of CT-004. Parsing is separate from running so it can be tested with plain
//! argument lists.

use std::time::Duration;

use clap::{Args, CommandFactory, Parser, Subcommand, ValueEnum, error::ErrorKind};
use pulse_core::fold::ThemeChoice;

use crate::exit::Exit;

#[derive(Parser, Debug)]
#[command(
    name = "pulse",
    version,
    about = "A calm system monitor: a window, or `pulse tui` in a terminal"
)]
struct Cli {
    #[command(flatten)]
    common: Common,
    #[command(subcommand)]
    mode: Option<Sub>,
}

#[derive(Args, Debug)]
struct Common {
    /// Colour theme; the saved one when omitted, else dark
    #[arg(long, value_enum, global = true)]
    theme: Option<Theme>,
    /// Seconds between samples, 0.5 to 5
    #[arg(long, value_name = "SECS", default_value = "1", value_parser = interval, global = true)]
    interval: f64,
    /// Remove every action entry point (no signals, no renice)
    #[arg(long, global = true)]
    read_only: bool,
    /// Neither read nor write ui.toml
    #[arg(long, global = true)]
    no_state: bool,
    /// Expand and collapse instantly in the window
    #[arg(long, global = true)]
    reduce_motion: bool,
    /// Diagnostics on stderr
    #[arg(long, global = true)]
    debug: bool,
}

#[derive(Subcommand, Debug)]
enum Sub {
    /// Run in this terminal with pixel graphs (kitty graphics or sixel)
    Tui {
        /// Skip detection and use this protocol
        #[arg(long, value_enum)]
        graphics: Option<Graphics>,
    },
    /// Sample once and print current readings and "Why slow?" findings
    Status(crate::status::Args),
    /// Ask a local model you installed to explain what is slowing this PC
    #[cfg(feature = "explain")]
    Explain(crate::explain::Args),
    /// Only here to say how to turn `explain` on
    #[cfg(not(feature = "explain"))]
    #[command(hide = true)]
    Explain {
        #[arg(num_args = 0.., trailing_var_arg = true, allow_hyphen_values = true)]
        _rest: Vec<String>,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Dark,
    Light,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Graphics {
    Kitty,
    Sixel,
}

fn interval(s: &str) -> Result<f64, String> {
    let v: f64 = s
        .parse()
        .map_err(|_| format!("`{s}` is not a number of seconds"))?;
    if (0.5..=5.0).contains(&v) {
        Ok(v)
    } else {
        Err(format!("{s} is outside 0.5 to 5 seconds"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Window,
    Tui {
        graphics: Option<Graphics>,
    },
    Status(crate::status::Args),
    #[cfg(feature = "explain")]
    Explain(crate::explain::Args),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub theme: Option<ThemeChoice>,
    pub interval: Duration,
    pub read_only: bool,
    pub no_state: bool,
    pub reduce_motion: bool,
    pub debug: bool,
}

/// `Err` carries the exit code; help and version text are already printed.
pub fn parse<I, T>(args: I) -> Result<(Mode, Options), Exit>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = Cli::try_parse_from(args).map_err(|e| {
        // clap prints help and version on stdout and every real error on stderr.
        let _ = e.print();
        match e.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => Exit::Ok,
            _ => {
                // clap leaves the usage line out of bad-value errors; CT-004 promises it.
                if !e.to_string().contains("Usage:") {
                    eprintln!("\n{}", Cli::command().render_usage());
                }
                Exit::Usage
            }
        }
    })?;
    let c = cli.common;
    let mode = match cli.mode {
        None => Mode::Window,
        Some(Sub::Tui { graphics }) => Mode::Tui { graphics },
        Some(Sub::Status(args)) => Mode::Status(args),
        #[cfg(feature = "explain")]
        Some(Sub::Explain(args)) => Mode::Explain(args),
        #[cfg(not(feature = "explain"))]
        Some(Sub::Explain { .. }) => {
            eprintln!(
                "pulse: `explain` is not in this build; rebuild with `cargo build --release --features explain`"
            );
            return Err(Exit::Usage);
        }
    };
    let opts = Options {
        theme: c.theme.map(|t| match t {
            Theme::Dark => ThemeChoice::Dark,
            Theme::Light => ThemeChoice::Light,
        }),
        interval: Duration::from_secs_f64(c.interval),
        read_only: c.read_only,
        no_state: c.no_state,
        reduce_motion: c.reduce_motion,
        debug: c.debug,
    };
    Ok((mode, opts))
}

#[cfg(test)]
mod tests;
