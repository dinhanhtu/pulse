//! The only place a child process is created: no shell, stdin closed, same process group, nice 10.

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use rustix::process::{Pid, setpriority_process};

use crate::capture::{self, Tap};

pub const STDOUT_CAP: usize = 64 * 1024;
pub const STDERR_CAP: usize = 8 * 1024;
const NICE: i32 = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeSpec {
    pub program: PathBuf,
    pub argv: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitKind {
    Code(i32),
    Signal(i32),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Captured {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// A started child, as far as the watchdog needs to know it. A trait so the runner is tested
/// without a process.
pub trait Running {
    fn id(&self) -> u32;
    fn try_wait(&mut self) -> io::Result<Option<ExitKind>>;
    /// Resident memory of the child itself, in MiB; `None` when it cannot be read.
    fn rss_mib(&self) -> Option<u64>;
    /// SIGKILL, then reap, so no zombie remains.
    fn kill(&mut self);
    fn finish(self: Box<Self>) -> Captured;
}

pub trait Spawner {
    fn spawn(&mut self, spec: &RuntimeSpec) -> io::Result<Box<dyn Running>>;
}

pub struct ProcessSpawner;

struct Proc {
    child: Child,
    out: Tap,
    err: Tap,
}

impl Spawner for ProcessSpawner {
    fn spawn(&mut self, spec: &RuntimeSpec) -> io::Result<Box<dyn Running>> {
        let mut child = Command::new(&spec.program)
            .args(&spec.argv)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        // Best effort: a refusal only means the child keeps normal priority.
        let _ = setpriority_process(Some(Pid::from_child(&child)), NICE);
        let out = capture::head(child.stdout.take().expect("piped"), STDOUT_CAP);
        let err = capture::tail(child.stderr.take().expect("piped"), STDERR_CAP);
        Ok(Box::new(Proc { child, out, err }))
    }
}

/// `VmRSS` of `/proc/<pid>/status`, in MiB.
pub fn parse_vmrss_mib(status: &str) -> Option<u64> {
    let kb: u64 = status
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(kb >> 10)
}

impl Running for Proc {
    fn id(&self) -> u32 {
        self.child.id()
    }

    fn try_wait(&mut self) -> io::Result<Option<ExitKind>> {
        Ok(self.child.try_wait()?.map(|s| match s.signal() {
            Some(sig) => ExitKind::Signal(sig),
            None => ExitKind::Code(s.code().unwrap_or(-1)),
        }))
    }

    fn rss_mib(&self) -> Option<u64> {
        let status = std::fs::read_to_string(format!("/proc/{}/status", self.child.id())).ok()?;
        parse_vmrss_mib(&status)
    }

    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    fn finish(self: Box<Self>) -> Captured {
        let Proc { out, err, .. } = *self;
        Captured {
            stdout: out.collect(),
            stderr: err.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vmrss_is_read_in_mib() {
        assert_eq!(
            parse_vmrss_mib("Name:\tx\nVmRSS:\t  204800 kB\nThreads: 1\n"),
            Some(200)
        );
        assert_eq!(parse_vmrss_mib("Name:\tx\n"), None);
        assert_eq!(parse_vmrss_mib("VmRSS: lots kB\n"), None);
    }
}
