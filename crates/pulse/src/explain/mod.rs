//! `pulse explain`: sample a short window, print the findings, then (with a yes) hand a scrubbed
//! prompt to the user's own local runtime. A separate short-lived process: it never runs while
//! the window or the terminal front end is up.

mod args;
mod observe;
mod render;

use std::io::{BufRead, IsTerminal, Write};

use pulse_explain::config::{self, ExplainConfig, LoadError};
use pulse_explain::hardcap;
use pulse_explain::outcome::ExplainOutcome;
use pulse_explain::spawn::ProcessSpawner;
use pulse_explain::{machine, prompt, sanitize, scrub};

pub use args::Args;

use crate::exit::Exit;

pub fn run(a: &Args) -> Exit {
    if a.print_config_example {
        print!("{}", config::EXAMPLE);
        return Exit::Ok;
    }
    // Before the half-minute of sampling, so a typo costs nothing.
    let cfg = if a.dry_run {
        None
    } else {
        match load(a) {
            Ok(c) => Some(c),
            Err(e) => return e,
        }
    };
    eprintln!("pulse: watching for {} s...", a.window);
    let diagnosis = observe::window(a.window);
    let text = prompt(&scrub(&diagnosis, &machine::read()));
    let Some(mut cfg) = cfg else {
        println!("{text}");
        return Exit::Ok;
    };
    print!("{}", render::findings(&diagnosis));
    let asking = !a.yes && std::io::stdin().is_terminal() && std::io::stderr().is_terminal();
    if a.show_prompt || asking {
        eprintln!("\nThe model will receive exactly this text:\n---\n{text}\n---");
    }
    if asking && !confirmed() {
        eprintln!("Nothing was run.");
        return Exit::Ok;
    }
    finish(&mut cfg, &text)
}

fn load(a: &Args) -> Result<ExplainConfig, Exit> {
    let path = a.config.clone().or_else(|| {
        config::default_path(
            std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
            std::env::var("HOME").ok().as_deref(),
        )
    });
    let Some(path) = path else {
        eprintln!("pulse: cannot find a config directory; pass --config FILE");
        return Err(Exit::Usage);
    };
    config::load(&path).map_err(|e: LoadError| {
        eprintln!("pulse: {e}");
        match e {
            LoadError::Missing(p) => {
                eprintln!(
                    "pulse: {} does not exist; `pulse explain --print-config-example` prints one to start from",
                    p.display()
                );
                Exit::Explain(5)
            }
            LoadError::Invalid { .. } => Exit::Usage,
        }
    })
}

fn confirmed() -> bool {
    eprint!("Run it? [y/N] ");
    let _ = std::io::stderr().flush();
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer).is_ok() && render::is_yes(&answer)
}

fn finish(cfg: &mut ExplainConfig, text: &str) -> Exit {
    if let Some(note) = hardcap::resolve(cfg, &mut ProcessSpawner) {
        eprintln!("{note}");
    }
    match pulse_explain::runner::run(cfg, text, &mut ProcessSpawner) {
        ExplainOutcome::Text(t) => {
            println!("\n{}\n\n{t}", sanitize::LABEL);
            Exit::Ok
        }
        ExplainOutcome::Failure(f) => {
            eprintln!("pulse: {}", f.message);
            Exit::Explain(f.reason.exit_code())
        }
    }
}
