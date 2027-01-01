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
        })
    }
}

impl core::error::Error for Error {}
