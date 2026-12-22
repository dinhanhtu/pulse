//! Flags of `pulse explain` (CT-007).

use std::path::PathBuf;

use clap::Args as ClapArgs;

/// Samples are 2 s apart, and the first finding needs three of them.
pub const WINDOW_SECS: std::ops::RangeInclusive<u32> = 4..=30;

#[derive(ClapArgs, Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// Seconds to watch before explaining, 4 to 30
    #[arg(long, value_name = "SECS", default_value = "6", value_parser = window)]
    pub window: u32,
    /// Print the exact text the model will receive, to stderr, before running it
    #[arg(long)]
    pub show_prompt: bool,
    /// Print the prompt to stdout and stop: no config needed, nothing is run
    #[arg(long)]
    pub dry_run: bool,
    /// Do not ask before running the model
    #[arg(short, long)]
    pub yes: bool,
    /// Use this config file instead of $XDG_CONFIG_HOME/pulse/explain.toml
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,
    /// Print an example explain.toml to stdout and stop; nothing is written
    #[arg(long)]
    pub print_config_example: bool,
}

fn window(s: &str) -> Result<u32, String> {
    let v: u32 = s
        .parse()
        .map_err(|_| format!("`{s}` is not a number of seconds"))?;
    if WINDOW_SECS.contains(&v) {
        Ok(v)
    } else {
        Err(format!("{s} is outside 4 to 30 seconds"))
    }
}
