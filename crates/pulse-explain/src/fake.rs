//! A scripted child and spawner for tests that need no process.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::spawn::{Captured, ExitKind, Running, RuntimeSpec, Spawner};

pub(crate) struct Fake {
    pub polls_left: AtomicU32,
    pub exit: ExitKind,
    pub rss: Option<u64>,
    pub killed: Arc<AtomicBool>,
    pub captured: Captured,
}

impl Fake {
    pub fn new(polls: u32, exit: ExitKind, rss: Option<u64>) -> Self {
        Self {
            polls_left: AtomicU32::new(polls),
            exit,
            rss,
            killed: Arc::default(),
            captured: Captured::default(),
        }
    }

    pub fn printing(mut self, out: &[u8], err: &[u8]) -> Self {
        self.captured = Captured {
            stdout: out.to_vec(),
            stderr: err.to_vec(),
        };
        self
    }
}

impl Running for Fake {
    fn id(&self) -> u32 {
        0
    }
    fn try_wait(&mut self) -> io::Result<Option<ExitKind>> {
        let left = self.polls_left.load(Ordering::SeqCst);
        if left == 0 {
            return Ok(Some(self.exit));
        }
        self.polls_left.store(left - 1, Ordering::SeqCst);
        Ok(None)
    }
    fn rss_mib(&self) -> Option<u64> {
        self.rss
    }
    fn kill(&mut self) {
        self.killed.store(true, Ordering::SeqCst);
    }
    fn finish(self: Box<Self>) -> Captured {
        self.captured
    }
}

/// Hands out one prepared child, or fails to start.
pub(crate) struct FakeSpawner {
    pub child: Option<Fake>,
    pub fail: Option<io::ErrorKind>,
    pub specs: Vec<RuntimeSpec>,
}

impl FakeSpawner {
    pub fn with(child: Fake) -> Self {
        Self {
            child: Some(child),
            fail: None,
            specs: Vec::new(),
        }
    }

    pub fn failing(kind: io::ErrorKind) -> Self {
        Self {
            child: None,
            fail: Some(kind),
            specs: Vec::new(),
        }
    }
}

impl Spawner for FakeSpawner {
    fn spawn(&mut self, spec: &RuntimeSpec) -> io::Result<Box<dyn Running>> {
        self.specs.push(spec.clone());
        match (self.fail, self.child.take()) {
            (Some(kind), _) => Err(io::Error::from(kind)),
            (None, Some(c)) => Ok(Box::new(c)),
            (None, None) => Err(io::Error::other("no child prepared")),
        }
    }
}
