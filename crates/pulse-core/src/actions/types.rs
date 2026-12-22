//! Plain data of the action API (CT-003).

use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sig {
    Term,
    Kill,
    Stop,
    Cont,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Signal(Sig),
    Renice(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    NotOwner,
    IsInit,
    IsSelf,
    IdentityChanged,
    WouldRaisePriority,
    ReadOnly,
    Gone,
    /// A second request while one is open (EC11).
    Busy,
    /// Confirm with a token that is unknown, already used or older than 60 s.
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionOutcome {
    Done,
    Refused(Reason),
    Failed(i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub pid: u32,
    pub start_ticks: u64,
    pub name: String,
    pub uid: u32,
}

#[derive(Debug, Clone)]
pub struct Pending {
    pub token: u64,
    pub kind: ActionKind,
    pub target: Target,
    pub created: Instant,
    pub(super) owner: String,
}

impl Pending {
    /// The text the front end must show before asking for confirmation.
    pub fn describe(&self) -> String {
        let what = match self.kind {
            ActionKind::Signal(s) => format!("send {} to", format!("{s:?}").to_uppercase()),
            ActionKind::Renice(n) => format!("set nice {n} on"),
        };
        format!(
            "{what} pid {} ({}), owned by {}",
            self.target.pid, self.target.name, self.owner
        )
    }
}
