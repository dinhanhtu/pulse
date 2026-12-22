//! `explain.toml`: read-only config of `pulse explain` (CT-007, data-model `ExplainConfig`).

use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

mod parse;
use parse::invalid;
pub use parse::parse;

pub const TIMEOUT_SECS: std::ops::RangeInclusive<u32> = 5..=600;
pub const MIN_MEMORY_MIB: u64 = 256;
const THREADS: std::ops::RangeInclusive<u32> = 1..=1024;
const CONTEXT: std::ops::RangeInclusive<u32> = 256..=131_072;
const MAX_TOKENS: std::ops::RangeInclusive<u32> = 1..=4096;
const GPU_LAYERS: std::ops::RangeInclusive<u32> = 0..=999;

/// The placeholders a `custom` argv template may use.
pub const PLACEHOLDERS: [&str; 5] = ["model", "threads", "ctx", "max_tokens", "prompt"];

/// Printed by `--print-config-example`. Newer llama.cpp builds do one-shot runs in
/// `llama-completion`; `llama-cli` there starts a chat, which `--no-conversation` no longer stops.
pub const EXAMPLE: &str = "\
# pulse explain: the one local program that writes the plain-language explanation.
# Nothing is downloaded and nothing leaves this computer; you install the runtime and the model.
[runtime]
kind = \"llama-cli\"            # or \"ollama\" or \"custom\"; no kind is chosen for you
# Newer llama.cpp builds run one-shot prompts in llama-completion (llama-cli starts a chat there).
command = \"llama-completion\"
model = \"/opt/models/model.gguf\"   # absolute path; for ollama the model name
# threads = 4                     # default: half the logical CPUs
# context = 2048
# max_tokens = 400
# gpu_layers = 0
# hard_cap = \"auto\"             # also bound memory with systemd-run when it works; default \"off\"

[limits]
# timeout_secs = 120              # 5 to 600
# memory_mib = 4096               # soft cap on the runtime's resident memory, 256 or more
";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeKind {
    LlamaCli,
    Ollama,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HardCap {
    Off,
    Auto,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExplainConfig {
    pub kind: RuntimeKind,
    pub command: String,
    /// A file path (llama-cli, custom) or a model name (ollama). Absent means exit 6 at run time.
    pub model: Option<String>,
    /// `None` means half the logical CPUs, decided where the machine is known.
    pub threads: Option<u32>,
    pub context: u32,
    pub max_tokens: u32,
    pub gpu_layers: u32,
    pub args: Vec<String>,
    pub hard_cap: HardCap,
    pub timeout_secs: u32,
    pub memory_mib: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LoadError {
    /// No file at the path: the feature is simply not configured (exit 5).
    Missing(PathBuf),
    /// Unreadable, unparsable or out of range (exit 64); `key` is the dotted name to fix.
    Invalid { key: String, message: String },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(p) => write!(f, "no config at {}", p.display()),
            Self::Invalid { key, message } => write!(f, "explain.toml: {key}: {message}"),
        }
    }
}

pub fn load(path: &Path) -> Result<ExplainConfig, LoadError> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(LoadError::Missing(path.to_owned()))
        }
        Err(e) => Err(invalid(
            "explain.toml",
            format!("cannot read {}: {e}", path.display()),
        )),
    }
}

/// `$XDG_CONFIG_HOME/pulse/explain.toml`, else `$HOME/.config/pulse/explain.toml`. A relative or
/// empty base is ignored, as the XDG spec says.
pub fn default_path(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    let abs = |v: Option<&str>| v.filter(|v| Path::new(v).is_absolute()).map(PathBuf::from);
    let base = abs(xdg).or_else(|| abs(home).map(|h| h.join(".config")))?;
    Some(base.join("pulse").join("explain.toml"))
}

#[cfg(test)]
mod tests;
