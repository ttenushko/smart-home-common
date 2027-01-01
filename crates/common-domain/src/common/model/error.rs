use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidArgument,
    InvalidState,
    Unavailable,
    Rejected,
    InvalidData,
    Storage,
    Network,
    Timeout,
    NotFound,
    Cancelled,
    Protocol,
    Unsupported,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidArgument => "invalid argument",
            Self::InvalidState => "invalid state",
            Self::Unavailable => "resource unavailable",
            Self::Rejected => "command rejected",
            Self::InvalidData => "invalid data",
            Self::Storage => "storage failure",
            Self::Network => "network failure",
            Self::Timeout => "operation timed out",
            Self::NotFound => "not found",
            Self::Cancelled => "operation cancelled",
            Self::Protocol => "protocol error",
            Self::Unsupported => "unsupported operation",
        })
    }
}

impl core::error::Error for Error {}
