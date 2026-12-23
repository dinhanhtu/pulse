//! `pulse status [--json] [--no-why] [--samples N]`: one-shot read-only snapshot and diagnosis.
//! Never initializes a UI toolkit, never reads or writes `ui.toml`, and works in pipes.

mod json;
mod json_writer;
mod text;

use std::thread;

use clap::Args as ClapArgs;
use pulse_core::sampler::{Sampler, SamplerConfig};
use pulse_core::snapshot::{Snapshot, VisibleSet};

use crate::cli::Options;
use crate::exit::Exit;

#[derive(ClapArgs, Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// Emit deterministic JSON (schema_version = 1) instead of plain text
    #[arg(long)]
    pub json: bool,
    /// Skip the "Why slow?" diagnostic reads
    #[arg(long)]
    pub no_why: bool,
    /// Number of sampling cycles (defaults to 1 with --no-why, else enough for two diag reads)
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..=10))]
    pub samples: Option<u32>,
}

pub fn run(args: &Args, opts: &Options) -> Exit {
    let cfg = SamplerConfig {
        interval: opts.interval,
        history_cap: 16,
        ..SamplerConfig::default()
    };
    let mut sampler = match Sampler::new(cfg.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("pulse status: {e}");
            return Exit::Usage;
        }
    };
    sampler.set_visible(VisibleSet {
        why_slow: !args.no_why,
        ..VisibleSet::default()
    });
    let total = args.samples.unwrap_or(if args.no_why {
        1
    } else {
        cfg.process_every() + 1
    });
    let info = pulse_core::sysinfo::read_system();
    let snap = sample_n(&mut sampler, total, opts.interval);
    let out = if args.json {
        json::format(&snap, &info)
    } else {
        text::format(&snap, &info)
    };
    println!("{out}");
    Exit::Ok
}

fn sample_n(sampler: &mut Sampler, count: u32, interval: std::time::Duration) -> Snapshot {
    let mut snap = sampler.latest();
    for i in 0..count {
        if i > 0 {
            thread::sleep(interval);
        }
        snap = sampler.sample();
    }
    (*snap).clone()
}

#[cfg(test)]
mod tests;
