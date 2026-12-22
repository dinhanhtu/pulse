//! Turns the config and the prompt into one program and its argument list. No shell is involved:
//! the prompt is a single argv element, whatever it contains.

use std::path::PathBuf;

use crate::config::{ExplainConfig, RuntimeKind};
use crate::spawn::RuntimeSpec;

/// A single pass, so text that a substitution brings in is never substituted again.
fn subst(arg: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(arg.len());
    let mut rest = arg;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let value = after.find('}').and_then(|close| {
            values
                .iter()
                .find(|(k, _)| *k == &after[..close])
                .map(|v| (v.1, close))
        });
        match value {
            Some((v, close)) => {
                out.push_str(v);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `cpus` decides the thread count when the config does not.
pub fn build(cfg: &ExplainConfig, prompt: &str, cpus: u16) -> RuntimeSpec {
    let model = cfg.model.as_deref().unwrap_or_default();
    let threads = cfg
        .threads
        .unwrap_or_else(|| u32::from((cpus / 2).max(1)))
        .to_string();
    let (ctx, max, gpu) = (
        cfg.context.to_string(),
        cfg.max_tokens.to_string(),
        cfg.gpu_layers.to_string(),
    );
    let argv: Vec<String> = match cfg.kind {
        RuntimeKind::LlamaCli => [
            "-m",
            model,
            "-p",
            prompt,
            "-t",
            &threads,
            "-c",
            &ctx,
            "-n",
            &max,
            "-ngl",
            &gpu,
            "--no-display-prompt",
            "--no-conversation",
            "--offline",
            "--log-disable",
        ]
        .map(str::to_owned)
        .to_vec(),
        RuntimeKind::Ollama => ["run", model, prompt, "--keepalive", "0", "--nowordwrap"]
            .map(str::to_owned)
            .to_vec(),
        RuntimeKind::Custom => {
            let values = [
                ("model", model),
                ("threads", threads.as_str()),
                ("ctx", ctx.as_str()),
                ("max_tokens", max.as_str()),
                ("prompt", prompt),
            ];
            cfg.args.iter().map(|a| subst(a, &values)).collect()
        }
    };
    RuntimeSpec {
        program: PathBuf::from(&cfg.command),
        argv,
    }
}

#[cfg(test)]
mod tests;
