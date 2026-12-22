//! What a run ends in (CT-007). The exit codes 5 to 9 belong to the reasons.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The runtime program is missing or cannot be started.
    NoRuntime,
    /// No model configured, the file is missing, or it is too large for the memory cap.
    NoModel,
    /// Non-zero exit, killed by a signal, or over the memory cap.
    RuntimeFailed,
    Timeout,
    EmptyOutput,
}

impl Reason {
    pub fn exit_code(self) -> u8 {
        match self {
            Self::NoRuntime => 5,
            Self::NoModel => 6,
            Self::RuntimeFailed => 7,
            Self::Timeout => 8,
            Self::EmptyOutput => 9,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub reason: Reason,
    /// One or more lines for stderr, naming what to change.
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExplainOutcome {
    /// Already sanitised.
    Text(String),
    Failure(Failure),
}

pub(crate) fn fail(reason: Reason, message: impl Into<String>) -> ExplainOutcome {
    ExplainOutcome::Failure(Failure {
        reason,
        message: message.into(),
    })
}
