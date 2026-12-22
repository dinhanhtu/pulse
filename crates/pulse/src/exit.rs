//! Process exit codes of CT-004.

use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Ok,
    Internal,
    /// `pulse tui` with stdout not a terminal.
    NotTty,
    /// `pulse tui` and no usable graphics protocol.
    NoGraphics,
    /// `pulse` could not create a window or GPU device.
    NoWindow,
    Usage,
    /// `pulse explain` failed: 5 no runtime, 6 no model, 7 runtime failed, 8 timeout, 9 empty.
    #[cfg(feature = "explain")]
    Explain(u8),
}

impl Exit {
    pub fn code(self) -> u8 {
        match self {
            Exit::Ok => 0,
            Exit::Internal => 1,
            Exit::NotTty => 2,
            Exit::NoGraphics => 3,
            Exit::NoWindow => 4,
            Exit::Usage => 64,
            #[cfg(feature = "explain")]
            Exit::Explain(code) => code,
        }
    }
}

impl From<Exit> for ExitCode {
    fn from(e: Exit) -> Self {
        ExitCode::from(e.code())
    }
}
