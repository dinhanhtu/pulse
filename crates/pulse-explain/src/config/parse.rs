//! Parsing and validation of `explain.toml`: unknown keys and bad values are reported against the
//! dotted key the user has to edit.

use std::fmt;
use std::path::Path;

use serde::Deserialize;

use super::{
    CONTEXT, ExplainConfig, GPU_LAYERS, HardCap, LoadError, MAX_TOKENS, MIN_MEMORY_MIB,
    PLACEHOLDERS, RuntimeKind, THREADS, TIMEOUT_SECS,
};

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    runtime: RawRuntime,
    #[serde(default)]
    limits: RawLimits,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawRuntime {
    kind: Option<RuntimeKind>,
    command: Option<String>,
    model: Option<String>,
    threads: Option<u32>,
    context: Option<u32>,
    max_tokens: Option<u32>,
    gpu_layers: Option<u32>,
    args: Option<Vec<String>>,
    hard_cap: Option<HardCap>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawLimits {
    timeout_secs: Option<u32>,
    memory_mib: Option<u64>,
}

pub(super) fn invalid(key: &str, message: impl Into<String>) -> LoadError {
    LoadError::Invalid {
        key: key.to_owned(),
        message: message.into(),
    }
}

/// The dotted key a toml error points at: the last `[table]` header above the span, plus the
/// left side of the line, so a bad value is reported against the key the user must edit.
fn key_at(text: &str, at: usize) -> String {
    let before = &text[..at.min(text.len())];
    let line_start = before.rfind('\n').map_or(0, |n| n + 1);
    let line = text[line_start..].lines().next().unwrap_or("").trim();
    if let Some(h) = line.strip_prefix('[') {
        return h.trim_end_matches(']').trim().to_owned();
    }
    let key = line.split('=').next().unwrap_or("").trim();
    let table = before[..line_start]
        .lines()
        .rev()
        .map(str::trim)
        .find_map(|l| l.strip_prefix('[').map(|h| h.trim_end_matches(']').trim()));
    match table {
        Some(t) => format!("{t}.{key}"),
        None => key.to_owned(),
    }
}

fn ranged<T: PartialOrd + fmt::Display + Copy>(
    key: &str,
    v: Option<T>,
    range: &std::ops::RangeInclusive<T>,
    default: T,
) -> Result<T, LoadError> {
    let v = v.unwrap_or(default);
    if range.contains(&v) {
        Ok(v)
    } else {
        Err(invalid(
            key,
            format!("{v} is out of range ({} to {})", range.start(), range.end()),
        ))
    }
}

/// Names between braces that are not one of the placeholders.
fn unknown_placeholder(arg: &str) -> Option<String> {
    let mut rest = arg;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let close = after.find('}')?;
        if !PLACEHOLDERS.contains(&&after[..close]) {
            return Some(format!("{{{}}}", &after[..close]));
        }
        rest = &after[close + 1..];
    }
    None
}

pub fn parse(text: &str) -> Result<ExplainConfig, LoadError> {
    let raw: Raw = toml::from_str(text).map_err(|e| {
        let key = e
            .span()
            .map_or_else(|| "explain.toml".to_owned(), |s| key_at(text, s.start));
        invalid(&key, e.message())
    })?;
    let r = raw.runtime;
    let kind = r
        .kind
        .ok_or_else(|| invalid("runtime.kind", "required: llama-cli, ollama or custom"))?;
    let command = match (r.command, kind) {
        (Some(c), _) => c,
        (None, RuntimeKind::LlamaCli) => "llama-cli".to_owned(),
        (None, RuntimeKind::Ollama) => "ollama".to_owned(),
        (None, RuntimeKind::Custom) => {
            return Err(invalid("runtime.command", "required for kind = \"custom\""));
        }
    };
    if kind != RuntimeKind::Ollama
        && r.model
            .as_deref()
            .is_some_and(|m| !Path::new(m).is_absolute())
    {
        return Err(invalid("runtime.model", "must be an absolute path"));
    }
    let args = r.args.unwrap_or_default();
    if let Some(p) = args.iter().find_map(|a| unknown_placeholder(a)) {
        return Err(invalid("runtime.args", format!("unknown placeholder {p}")));
    }
    let threads = match r.threads {
        Some(t) => Some(ranged("runtime.threads", Some(t), &THREADS, 1)?),
        None => None,
    };
    let memory_mib = raw.limits.memory_mib.unwrap_or(4096);
    if memory_mib < MIN_MEMORY_MIB {
        return Err(invalid(
            "limits.memory_mib",
            format!("{memory_mib} is below the minimum {MIN_MEMORY_MIB}"),
        ));
    }
    Ok(ExplainConfig {
        kind,
        command,
        model: r.model,
        threads,
        context: ranged("runtime.context", r.context, &CONTEXT, 2048)?,
        max_tokens: ranged("runtime.max_tokens", r.max_tokens, &MAX_TOKENS, 400)?,
        gpu_layers: ranged("runtime.gpu_layers", r.gpu_layers, &GPU_LAYERS, 0)?,
        args,
        hard_cap: r.hard_cap.unwrap_or(HardCap::Off),
        timeout_secs: ranged(
            "limits.timeout_secs",
            raw.limits.timeout_secs,
            &TIMEOUT_SECS,
            120,
        )?,
        memory_mib,
    })
}
