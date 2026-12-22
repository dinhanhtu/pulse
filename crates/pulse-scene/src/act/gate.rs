use std::os::unix::fs::MetadataExt;

use pulse_core::actions::{ActionKind, ActionOutcome, Actions, Pending, Reason};

use super::{Subject, reason_text};

/// The one pending confirmation of a front end (FR-020..FR-023). It asks `Actions::request` and
/// reports what the core answers, so a refusal can never differ from what the core enforces.
pub struct Gate {
    actions: Actions,
    read_only: bool,
    open: Option<Pending>,
}

impl Gate {
    pub fn new(read_only: bool) -> Self {
        let uid = std::fs::metadata("/proc/self").map_or(u32::MAX, |m| m.uid());
        Self::with_identity(read_only, std::process::id(), uid)
    }

    pub fn with_identity(read_only: bool, self_pid: u32, uid: u32) -> Self {
        Self {
            actions: Actions::new(read_only, self_pid, uid),
            read_only,
            open: None,
        }
    }

    /// False with `--read-only`: no menu, no key and no selection reaches an action (FR-023).
    pub fn enabled(&self) -> bool {
        !self.read_only
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether the core would refuse `kind` now. Asking is a request that is cancelled again, so
    /// nothing stays open (unless one already is: that answers Busy).
    pub fn probe(&mut self, kind: ActionKind, s: &Subject) -> Option<Reason> {
        match self.actions.request(kind, &s.entry()) {
            Ok(p) => {
                self.actions.cancel(p.token);
                None
            }
            Err(r) => Some(r),
        }
    }

    pub fn request(&mut self, kind: ActionKind, s: &Subject) -> Result<(), Reason> {
        self.open = Some(self.actions.request(kind, &s.entry())?);
        Ok(())
    }

    pub fn pending(&self) -> Option<&Pending> {
        self.open.as_ref()
    }

    /// Pid, command, owner and action (FR-021).
    pub fn describe(&self) -> Option<String> {
        self.open.as_ref().map(Pending::describe)
    }

    /// Runs the open action and says what happened; None when nothing was open.
    pub fn confirm(&mut self) -> Option<String> {
        let p = self.open.take()?;
        Some(match self.actions.confirm(p.token) {
            ActionOutcome::Done => format!("Done: {}", p.describe()),
            ActionOutcome::Refused(r) => format!("Not done: {}", reason_text(r)),
            ActionOutcome::Failed(e) => {
                format!("Not done: {}", std::io::Error::from_raw_os_error(e))
            }
        })
    }

    pub fn cancel(&mut self) {
        if let Some(p) = self.open.take() {
            self.actions.cancel(p.token);
        }
    }
}
