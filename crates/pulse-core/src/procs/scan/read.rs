//! Cheapest possible reads of `/proc/<pid>/stat`: one `openat` relative to an open `/proc`
//! directory, one `read` into a reused buffer, one `close`. `fs::read_to_string` adds a `statx`,
//! an `lseek` and a second `read` per file, which is half the syscalls of a whole scan.

use std::fmt::Write as _;
use std::os::fd::OwnedFd;
use std::path::Path;

use rustix::fs::{Dir, Mode, OFlags, openat};

pub struct ProcDir {
    fd: OwnedFd,
    rel: String,
}

impl ProcDir {
    pub fn open(root: &Path) -> Option<Self> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        let fd = rustix::fs::open(root, flags, Mode::empty()).ok()?;
        Some(Self {
            fd,
            rel: String::new(),
        })
    }

    /// Every all-digit entry name, i.e. every pid.
    pub fn pids(&self) -> Vec<u32> {
        let Ok(mut dir) = Dir::read_from(&self.fd) else {
            return Vec::new();
        };
        let mut out = Vec::with_capacity(512);
        while let Some(Ok(e)) = dir.read() {
            let name = e.file_name().to_bytes();
            if !name.is_empty()
                && name.iter().all(u8::is_ascii_digit)
                && let Some(pid) = std::str::from_utf8(name).ok().and_then(|n| n.parse().ok())
            {
                out.push(pid);
            }
        }
        out
    }

    /// `buf` is cleared and filled; a stat line is far below its capacity, so one read is the
    /// whole file. `None` when the process vanished or is hidden.
    pub fn read_stat(&mut self, pid: u32, buf: &mut Vec<u8>) -> Option<usize> {
        self.rel.clear();
        let _ = write!(self.rel, "{pid}/stat");
        let f = openat(
            &self.fd,
            self.rel.as_str(),
            OFlags::RDONLY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .ok()?;
        buf.resize(2048, 0);
        let n = rustix::io::read(&f, &mut buf[..]).ok()?;
        (n > 0 && n < buf.len()).then_some(n)
    }
}
