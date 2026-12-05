//! Why a token operation failed, and why a secret was rejected.

use std::fmt;

/// Why a token operation failed. `Storage` and `Hook` carry a fixed description, never a driver message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenError {
    /// A scope whose route pattern is empty or has a `*` that is not its last character; names the pattern.
    InvalidScope(String),
    /// The token store failed; a fixed description.
    Storage(&'static str),
    /// A hook around the operation failed; a fixed description.
    Hook(&'static str),
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScope(p) => write!(f, "invalid scope route pattern: {p:?}"),
            Self::Storage(s) => write!(f, "storage failed: {s}"),
            Self::Hook(s) => write!(f, "hook failed: {s}"),
        }
    }
}

impl std::error::Error for TokenError {}

/// Why [`crate::ApiTokens::verify`] refused a secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenRejected {
    /// Not shaped like a token (wrong prefix or length).
    Malformed,
    /// No such token.
    Unknown,
    /// Past its expiry.
    Expired,
    /// Revoked.
    Revoked,
}

impl fmt::Display for TokenRejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Malformed => "token is malformed",
            Self::Unknown => "token is unknown",
            Self::Expired => "token has expired",
            Self::Revoked => "token was revoked",
        })
    }
}

impl std::error::Error for TokenRejected {}
