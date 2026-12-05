//! The error every port returns.

use std::fmt;

/// Why a members operation failed. `Storage` and `Secrets` carry a fixed description, never a driver message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MembersError {
    /// A member id that is not `[1-9][0-9]*` in a `u64`.
    InvalidId(String),
    /// An installation id that is not a lowercase hyphenated UUID.
    InvalidInstallation(String),
    /// No such member, grant or link.
    NotFound,
    /// A revision check failed or the record already exists.
    Conflict,
    /// The port's area has no implementation bound.
    Unavailable {
        /// The area that is not bound.
        area: &'static str,
    },
    /// The member store failed; a fixed description.
    Storage(&'static str),
    /// The secret store failed; a fixed description.
    Secrets(&'static str),
    /// The member's local user could not be linked, created or updated.
    LocalUser {
        /// A stable machine code.
        code: String,
        /// A human message.
        message: String,
    },
}

impl fmt::Display for MembersError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId(s) => write!(f, "invalid member id: {s}"),
            Self::InvalidInstallation(s) => write!(f, "invalid installation id: {s}"),
            Self::NotFound => f.write_str("not found"),
            Self::Conflict => f.write_str("conflict"),
            Self::Unavailable { area } => write!(f, "{area} is not available"),
            Self::Storage(s) => write!(f, "storage failed: {s}"),
            Self::Secrets(s) => write!(f, "secrets failed: {s}"),
            Self::LocalUser { code, message } => write!(f, "local user {code}: {message}"),
        }
    }
}

impl std::error::Error for MembersError {}
