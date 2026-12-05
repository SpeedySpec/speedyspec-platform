//! What the journal contracts' operations can fail with.

use std::fmt;

/// A journal failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalError {
    /// A malformed entry or diff; names the offending field (`id`, `createdAt`, `params.body`).
    Invalid(String),
    /// The store or its transaction failed; carries the cause as text.
    Store(String),
}

impl fmt::Display for JournalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JournalError::Invalid(field) => write!(f, "invalid journal entry: {field}"),
            JournalError::Store(why) => write!(f, "journal store failed: {why}"),
        }
    }
}

impl std::error::Error for JournalError {}
