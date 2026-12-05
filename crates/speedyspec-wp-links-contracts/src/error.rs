//! What the links ports report.

use std::fmt;

/// A failure a links operation cannot hide.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BookmarkError {
    /// The database reported a failure.
    Database(String),
    /// A hook callback failed.
    Hook(String),
    /// A PHP throwable WordPress's own code raises, with its class and message.
    Thrown(String),
}

impl fmt::Display for BookmarkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BookmarkError::Database(e) => write!(f, "the database failed: {e}"),
            BookmarkError::Hook(e) => write!(f, "a hook failed: {e}"),
            BookmarkError::Thrown(e) => f.write_str(e),
        }
    }
}

impl std::error::Error for BookmarkError {}
