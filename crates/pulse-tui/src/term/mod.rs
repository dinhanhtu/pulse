//! Raw mode, alternate screen and their restoration on every way out (FE-018, INT-004).

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use rustix::io::Errno;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::graphics::{Protocol, tmux};

pub const ENTER: &[u8] = b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H";

/// What puts the terminal back: images deleted, cursor shown, main screen, colours reset.
pub fn restore_bytes(proto: Option<Protocol>, in_tmux: bool) -> Vec<u8> {
    let mut out = Vec::new();
    if proto == Some(Protocol::Kitty) {
        tmux::push(&mut out, in_tmux, b"\x1b_Ga=d,d=a\x1b\\");
    }
    out.extend_from_slice(b"\x1b[?25h\x1b[?1049l\x1b[0m");
    out
}

/// Runs its action at most once however many exits race: Drop, the panic hook, a signal.
pub struct Restorer {
    active: AtomicBool,
    bytes: Mutex<Vec<u8>>,
}

impl Restorer {
    pub const fn new() -> Self {
        Self {
            active: AtomicBool::new(false),
            bytes: Mutex::new(Vec::new()),
        }
    }

    pub fn arm(&self, bytes: Vec<u8>) {
        *self.bytes.lock().unwrap_or_else(PoisonError::into_inner) = bytes;
        self.active.store(true, Ordering::SeqCst);
    }

    /// Returns false when it already ran or was never armed.
    pub fn run(&self, act: impl FnOnce(&[u8])) -> bool {
        if !self.active.swap(false, Ordering::SeqCst) {
            return false;
        }
        act(&self.bytes.lock().unwrap_or_else(PoisonError::into_inner));
        true
    }
}

impl Default for Restorer {
    fn default() -> Self {
        Self::new()
    }
}

static RESTORER: Restorer = Restorer::new();
static HOOKS: AtomicBool = AtomicBool::new(false);

/// Writes straight to fd 1, not through std's stdout lock, so it is safe from a panic hook
/// and a signal thread while the main thread is mid-write.
fn restore_now() {
    RESTORER.run(|bytes| {
        let mut rest = bytes;
        while !rest.is_empty() {
            match rustix::io::write(rustix::stdio::stdout(), rest) {
                Ok(n) => rest = &rest[n..],
                Err(Errno::INTR) => {}
                Err(_) => break,
            }
        }
        let _ = crossterm::terminal::disable_raw_mode();
    });
}

/// The release profile aborts on panic, so the hook is the only place a panic can restore.
fn install_hooks() -> io::Result<()> {
    if HOOKS.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_now();
        prev(info);
    }));
    let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP])?;
    std::thread::Builder::new()
        .name("pulse-signals".into())
        .spawn(move || {
            if let Some(sig) = signals.forever().next() {
                restore_now();
                std::process::exit(128 + sig);
            }
        })?;
    Ok(())
}

/// Holds the terminal in raw mode; dropping it puts everything back.
pub struct Guard(());

impl Guard {
    /// Raw mode only: detection needs unechoed replies before the screen is taken.
    pub fn enter() -> io::Result<Self> {
        crossterm::terminal::enable_raw_mode()?;
        RESTORER.arm(Vec::new());
        let guard = Guard(());
        install_hooks()?;
        Ok(guard)
    }

    /// Takes the alternate screen; from here every exit also deletes images and shows the cursor.
    pub fn screen(&self, proto: Protocol, in_tmux: bool) -> io::Result<()> {
        RESTORER.arm(restore_bytes(Some(proto), in_tmux));
        let mut out = io::stdout().lock();
        out.write_all(ENTER)?;
        out.flush()
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        restore_now();
    }
}

#[cfg(test)]
mod tests;
