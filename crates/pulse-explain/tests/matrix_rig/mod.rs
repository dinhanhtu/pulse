//! A real fake runtime, and a spawner that proves every child was reaped.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use pulse_explain::config::{self, ExplainConfig};
use pulse_explain::spawn::{Captured, ExitKind, ProcessSpawner, Running, RuntimeSpec, Spawner};

pub const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-runtime.sh");

/// A `custom` runtime that runs the script in `mode`.
pub fn custom(mode: &str) -> ExplainConfig {
    config::parse(&format!(
        "[runtime]\nkind = \"custom\"\ncommand = \"{SCRIPT}\"\nargs = [\"{mode}\", \"{{prompt}}\"]\n"
    ))
    .expect("valid config")
}

/// Starts the real program and records its pid.
#[derive(Default)]
pub struct PidSpy {
    pub pids: Arc<Mutex<Vec<u32>>>,
    pub specs: Vec<RuntimeSpec>,
}

struct Spied(Box<dyn Running>);

impl Spawner for PidSpy {
    fn spawn(&mut self, spec: &RuntimeSpec) -> io::Result<Box<dyn Running>> {
        self.specs.push(spec.clone());
        let child = ProcessSpawner.spawn(spec)?;
        self.pids.lock().unwrap().push(child.id());
        Ok(Box::new(Spied(child)))
    }
}

impl Running for Spied {
    fn id(&self) -> u32 {
        self.0.id()
    }
    fn try_wait(&mut self) -> io::Result<Option<ExitKind>> {
        self.0.try_wait()
    }
    fn rss_mib(&self) -> Option<u64> {
        self.0.rss_mib()
    }
    fn kill(&mut self) {
        self.0.kill();
    }
    fn finish(self: Box<Self>) -> Captured {
        self.0.finish()
    }
}

impl PidSpy {
    /// A zombie would still have a `/proc` entry.
    pub fn assert_all_reaped(&self) {
        for pid in self.pids.lock().unwrap().iter() {
            assert!(
                !Path::new(&format!("/proc/{pid}")).exists(),
                "pid {pid} was not reaped"
            );
        }
    }
}

pub fn sparse_file(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("pulse-matrix-{}-{name}", std::process::id()));
    std::fs::File::create(&p).unwrap();
    p
}
