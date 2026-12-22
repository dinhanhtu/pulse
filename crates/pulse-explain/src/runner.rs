//! One run (CT-007): check the model, start the runtime, watch it, turn its output into text or
//! a failure with an exit code. Every path ends with the child reaped.

use crate::adapters;
use crate::config::{ExplainConfig, RuntimeKind};
use crate::hardcap;
use crate::machine;
use crate::outcome::{ExplainOutcome, Reason, fail};
use crate::sanitize::sanitize;
use crate::spawn::{Captured, ExitKind, Spawner};
use crate::watchdog::{Timing, Verdict, watch};

/// Bytes of stderr shown after a failed run; the runtime's last words are the useful ones.
const STDERR_SHOWN: usize = 400;
const STDERR_LINES: usize = 3;
/// A model larger than this share of the cap cannot be loaded with room for its working memory.
const MODEL_SHARE_PERCENT: u64 = 80;

pub fn run(cfg: &ExplainConfig, prompt: &str, spawner: &mut dyn Spawner) -> ExplainOutcome {
    run_timed(
        cfg,
        prompt,
        machine::read().cpus,
        spawner,
        &Timing::standard(cfg.timeout_secs),
    )
}

pub(crate) fn run_timed(
    cfg: &ExplainConfig,
    prompt: &str,
    cpus: u16,
    spawner: &mut dyn Spawner,
    timing: &Timing,
) -> ExplainOutcome {
    if let Some(refused) = check_model(cfg) {
        return refused;
    }
    let mut spec = adapters::build(cfg, prompt, cpus);
    if cfg.hard_cap == crate::config::HardCap::Auto {
        spec = hardcap::wrap(spec, cfg.memory_mib);
    }
    let mut child = match spawner.spawn(&spec) {
        Ok(c) => c,
        Err(e) => return start_failure(cfg, &e),
    };
    let verdict = match watch(child.as_mut(), timing, cfg.memory_mib) {
        Ok(v) => v,
        Err(e) => {
            child.kill();
            return fail(
                Reason::RuntimeFailed,
                format!("could not wait for the runtime: {e}"),
            );
        }
    };
    let captured = child.finish();
    match verdict {
        Verdict::TimedOut => fail(
            Reason::Timeout,
            format!(
                "the runtime did not finish in {} s and was stopped; raise limits.timeout_secs in explain.toml or use a smaller model",
                cfg.timeout_secs
            ),
        ),
        Verdict::MemoryBreach { rss_mib } => fail(
            Reason::RuntimeFailed,
            format!(
                "the runtime used {rss_mib} MiB, over limits.memory_mib = {}, and was stopped",
                cfg.memory_mib
            ),
        ),
        Verdict::Exited(ExitKind::Code(0)) => text(&captured),
        Verdict::Exited(exit) => fail(Reason::RuntimeFailed, exit_message(exit, &captured)),
    }
}

fn check_model(cfg: &ExplainConfig) -> Option<ExplainOutcome> {
    let Some(model) = cfg.model.as_deref() else {
        let wanted = cfg.kind == RuntimeKind::Ollama
            || cfg.kind == RuntimeKind::LlamaCli
            || cfg.args.iter().any(|a| a.contains("{model}"));
        return wanted.then(|| {
            fail(
                Reason::NoModel,
                "no model is set: add runtime.model to explain.toml",
            )
        });
    };
    if cfg.kind == RuntimeKind::Ollama {
        return None;
    }
    let len = match std::fs::metadata(model) {
        Ok(m) if m.is_file() => m.len(),
        _ => {
            return Some(fail(
                Reason::NoModel,
                format!("the model file {model} does not exist; fix runtime.model in explain.toml"),
            ));
        }
    };
    let limit = (cfg.memory_mib << 20) / 100 * MODEL_SHARE_PERCENT;
    (len > limit).then(|| {
        fail(
            Reason::NoModel,
            format!(
                "the model file is {} MiB, over {MODEL_SHARE_PERCENT}% of limits.memory_mib = {}; use a smaller model or raise the limit",
                len >> 20,
                cfg.memory_mib
            ),
        )
    })
}

fn start_failure(cfg: &ExplainConfig, e: &std::io::Error) -> ExplainOutcome {
    use std::io::ErrorKind::{NotFound, PermissionDenied};
    if matches!(e.kind(), NotFound | PermissionDenied) {
        return fail(
            Reason::NoRuntime,
            format!(
                "cannot run `{}` ({e}); install it or set runtime.command in explain.toml (see `pulse explain --print-config-example`)",
                cfg.command
            ),
        );
    }
    fail(
        Reason::RuntimeFailed,
        format!("could not start `{}`: {e}", cfg.command),
    )
}

fn text(c: &Captured) -> ExplainOutcome {
    let out = sanitize(&String::from_utf8_lossy(&c.stdout));
    if out.is_empty() {
        return fail(
            Reason::EmptyOutput,
            "the runtime finished but printed nothing",
        );
    }
    ExplainOutcome::Text(out)
}

fn exit_message(exit: ExitKind, c: &Captured) -> String {
    let what = match exit {
        ExitKind::Code(n) => format!("exited with status {n}"),
        ExitKind::Signal(s) => format!("was killed by signal {s}"),
    };
    let from = c.stderr.len().saturating_sub(STDERR_SHOWN);
    let tail = sanitize(&String::from_utf8_lossy(&c.stderr[from..]));
    let lines: Vec<&str> = tail.lines().filter(|l| !l.trim().is_empty()).collect();
    let last = &lines[lines.len().saturating_sub(STDERR_LINES)..];
    format!("the runtime {what}\n{}", last.join("\n"))
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests;
