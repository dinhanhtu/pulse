//! Confirm-gated process actions (CT-003). `request` only validates; `confirm` is the single
//! place that touches the system, and it re-checks the process identity first (BL-005, BL-006).

use std::path::Path;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use rustix::process::{self, Pid, PidfdFlags, Signal};

use crate::procs::ProcessEntry;
use crate::procs::scan::identity;
use crate::procs::users::UserNames;

mod types;
pub use types::*;

pub const EXPIRY: Duration = Duration::from_secs(60);

pub struct Actions {
    read_only: bool,
    self_pid: u32,
    uid: u32,
    users: UserNames,
    next_token: u64,
    open: Option<Pending>,
    proc_root: &'static Path,
}

impl Actions {
    pub fn new(read_only: bool, self_pid: u32, uid: u32) -> Self {
        Self {
            read_only,
            self_pid,
            uid,
            users: UserNames::load(),
            next_token: 1,
            open: None,
            proc_root: Path::new("/proc"),
        }
    }

    pub fn request(&mut self, kind: ActionKind, target: &ProcessEntry) -> Result<Pending, Reason> {
        self.request_at(kind, target, Instant::now())
    }

    pub fn request_at(
        &mut self,
        kind: ActionKind,
        t: &ProcessEntry,
        now: Instant,
    ) -> Result<Pending, Reason> {
        if self.read_only {
            return Err(Reason::ReadOnly);
        }
        if t.pid == 1 {
            return Err(Reason::IsInit);
        }
        if t.pid == self.self_pid {
            return Err(Reason::IsSelf);
        }
        if t.uid != self.uid {
            return Err(Reason::NotOwner);
        }
        // Raising priority (a lower nice) needs privilege; equal is a no-op the user did not mean.
        if matches!(kind, ActionKind::Renice(n) if n <= t.nice || n > 19) {
            return Err(Reason::WouldRaisePriority);
        }
        if self
            .open
            .as_ref()
            .is_some_and(|p| now.duration_since(p.created) < EXPIRY)
        {
            return Err(Reason::Busy);
        }
        let token = self.next_token;
        self.next_token += 1;
        let target = Target {
            pid: t.pid,
            start_ticks: t.start_ticks,
            name: t.name.clone(),
            uid: t.uid,
        };
        let p = Pending {
            token,
            kind,
            target,
            created: now,
            owner: self.users.name(t.uid),
        };
        self.open = Some(p.clone());
        Ok(p)
    }

    pub fn cancel(&mut self, token: u64) {
        if self.open.as_ref().is_some_and(|p| p.token == token) {
            self.open = None;
        }
    }

    pub fn confirm(&mut self, token: u64) -> ActionOutcome {
        self.confirm_at(token, Instant::now())
    }

    pub fn confirm_at(&mut self, token: u64, now: Instant) -> ActionOutcome {
        // Taken, not borrowed: whatever happens next, this confirmation is spent (one per action).
        let Some(p) = self.open.take_if(|p| p.token == token) else {
            return ActionOutcome::Refused(Reason::Expired);
        };
        if now.duration_since(p.created) >= EXPIRY {
            return ActionOutcome::Refused(Reason::Expired);
        }
        self.perform(&p)
    }

    fn perform(&self, p: &Pending) -> ActionOutcome {
        let Some(pid) = Pid::from_raw(p.target.pid as i32) else {
            return ActionOutcome::Refused(Reason::Gone);
        };
        let gone = |e: Errno| {
            if e == Errno::SRCH {
                ActionOutcome::Refused(Reason::Gone)
            } else {
                ActionOutcome::Failed(e.raw_os_error())
            }
        };
        match p.kind {
            ActionKind::Signal(s) => {
                // The pidfd pins this process: once it is open, a recycled pid cannot receive
                // the signal, so the identity check below is race-free.
                let fd = match process::pidfd_open(pid, PidfdFlags::empty()) {
                    Ok(fd) => fd,
                    Err(e) => return gone(e),
                };
                if let Some(refused) = self.check_identity(p) {
                    return refused;
                }
                let sig = match s {
                    Sig::Term => Signal::TERM,
                    Sig::Kill => Signal::KILL,
                    Sig::Stop => Signal::STOP,
                    Sig::Cont => Signal::CONT,
                };
                process::pidfd_send_signal(&fd, sig).map_or_else(gone, |_| ActionOutcome::Done)
            }
            ActionKind::Renice(n) => {
                // setpriority has no pidfd form; the window between check and call is a few
                // microseconds and the check is repeated for the nice value too.
                if let Some(refused) = self.check_identity(p) {
                    return refused;
                }
                match identity(self.proc_root, p.target.pid) {
                    Some((_, cur)) if n <= cur => {
                        return ActionOutcome::Refused(Reason::WouldRaisePriority);
                    }
                    _ => {}
                }
                process::setpriority_process(Some(pid), n)
                    .map_or_else(gone, |_| ActionOutcome::Done)
            }
        }
    }

    fn check_identity(&self, p: &Pending) -> Option<ActionOutcome> {
        match identity(self.proc_root, p.target.pid) {
            None => Some(ActionOutcome::Refused(Reason::Gone)),
            Some((start, _)) if start != p.target.start_ticks => {
                Some(ActionOutcome::Refused(Reason::IdentityChanged))
            }
            Some(_) => None,
        }
    }
}

#[cfg(test)]
mod tests;
