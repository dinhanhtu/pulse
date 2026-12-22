//! A real pty for tests: the test is the terminal, the code under test is the program.
#![allow(dead_code)]

use std::fs::File;
use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{Mode, OFlags, open};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, tcgetattr};

pub struct Pty {
    pub master: OwnedFd,
    pub slave: OwnedFd,
}

impl Pty {
    pub fn open() -> io::Result<Pty> {
        let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY)?;
        grantpt(&master)?;
        unlockpt(&master)?;
        let name = ptsname(&master, Vec::new())?;
        let slave = open(
            name.as_c_str(),
            OFlags::RDWR | OFlags::NOCTTY,
            Mode::empty(),
        )?;
        Ok(Pty { master, slave })
    }

    pub fn slave_file(&self) -> File {
        File::from(self.slave.try_clone().expect("dup slave"))
    }

    /// Reads whatever the program wrote, waiting up to `wait` for the first byte.
    pub fn read_some(&self, wait: Duration) -> Vec<u8> {
        let t = Timespec {
            tv_sec: wait.as_secs() as i64,
            tv_nsec: i64::from(wait.subsec_nanos()),
        };
        let mut fds = [PollFd::new(&self.master, PollFlags::IN)];
        if poll(&mut fds, Some(&t)).unwrap_or(0) == 0 {
            return Vec::new();
        }
        let mut buf = [0u8; 4096];
        let n = rustix::io::read(&self.master, &mut buf).unwrap_or(0);
        buf[..n].to_vec()
    }

    /// Collects output until `needle` shows up or `within` passes.
    pub fn read_until(&self, out: &mut Vec<u8>, needle: &[u8], within: Duration) -> bool {
        let end = Instant::now() + within;
        while Instant::now() < end {
            if out.windows(needle.len()).any(|w| w == needle) {
                return true;
            }
            out.extend(self.read_some(Duration::from_millis(50)));
        }
        out.windows(needle.len()).any(|w| w == needle)
    }

    pub fn write(&self, bytes: &[u8]) {
        rustix::io::write(self.master.as_fd(), bytes).expect("write master");
    }

    /// Cooked mode means line editing and echo are back on.
    pub fn is_cooked(&self) -> bool {
        let t = tcgetattr(&self.slave).expect("tcgetattr");
        t.local_modes
            .contains(LocalModes::ICANON | LocalModes::ECHO)
    }
}
