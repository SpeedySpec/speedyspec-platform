//! What the comments ports report.

use std::fmt;

use speedyspec_php_serialize::PhpValue;

/// A failure a comments operation cannot hide.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommentError {
    /// The database reported a failure.
    Database(String),
    /// A hook callback failed.
    Hook(String),
    /// A PHP throwable WordPress's own code raises, with its class and message.
    Thrown(String),
}

impl fmt::Display for CommentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommentError::Database(e) => write!(f, "the database failed: {e}"),
            CommentError::Hook(e) => write!(f, "a hook failed: {e}"),
            CommentError::Thrown(e) => f.write_str(e),
        }
    }
}

impl std::error::Error for CommentError {}

/// What a comment write reports: the `WP_Error` it returned, or a failure it could not hide.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CommentWriteError {
    /// A `WP_Error` a write returned: its code, message, data `status` when it has one, and the data itself (a
    /// route that adds its own status with `WP_Error::add_data()` answers the old data as `additional_data`).
    Refused {
        /// The `WP_Error` code.
        code: String,
        /// The `WP_Error` message.
        message: String,
        /// The `status` key of the error's data, when it has one.
        status: Option<u16>,
        /// The error's data under its code, as `get_error_data()` gives it (`Null` when it has none).
        data: PhpValue,
    },
    /// The write could not run.
    Failed(CommentError),
}

impl fmt::Display for CommentWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommentWriteError::Refused { code, message, .. } => write!(f, "{code}: {message}"),
            CommentWriteError::Failed(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for CommentWriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CommentWriteError::Refused { .. } => None,
            CommentWriteError::Failed(e) => Some(e),
        }
    }
}

impl From<CommentError> for CommentWriteError {
    fn from(error: CommentError) -> Self {
        CommentWriteError::Failed(error)
    }
}
