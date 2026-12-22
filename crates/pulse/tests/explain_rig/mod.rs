//! Running the real `pulse explain` against the fake runtime of pulse-explain's tests.
#![allow(dead_code)] // each test binary uses a part of it

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub const SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../pulse-explain/tests/fake-runtime.sh"
);

/// A config file in the temp dir, removed on drop.
pub struct ConfigFile(PathBuf);

impl ConfigFile {
    pub fn custom(name: &str, mode: &str) -> Self {
        Self::text(
            name,
            &format!(
                "[runtime]\nkind = \"custom\"\ncommand = \"{SCRIPT}\"\nargs = [\"{mode}\", \"{{prompt}}\"]\n"
            ),
        )
    }

    pub fn text(name: &str, body: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "pulse-explain-cli-{}-{name}.toml",
            std::process::id()
        ));
        std::fs::write(&p, body).unwrap();
        Self(p)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn arg(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for ConfigFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// stdin closed, so there is never a question.
pub fn explain(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .arg("explain")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("run pulse")
}

pub fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}
