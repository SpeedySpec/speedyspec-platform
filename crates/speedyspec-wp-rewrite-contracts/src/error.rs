use std::any::Any;
use std::fmt;
use std::rc::Rc;

use speedyspec_wp_hooks_contracts::HookError;

/// Why a rewrite operation failed: an option or a hook callback failed.
///
/// `cause` is what a language bridge needs to rethrow the original failure unchanged (a PHP callback's exception
/// object), carried from [`HookError::payload`].
#[derive(Clone)]
pub struct RewriteError {
    /// What failed, in words.
    pub message: String,
    /// The original failure, when a bridge needs to rethrow it.
    pub cause: Option<Rc<dyn Any>>,
}

impl RewriteError {
    /// An error with no cause.
    pub fn new(message: impl Into<String>) -> RewriteError {
        RewriteError {
            message: message.into(),
            cause: None,
        }
    }
}

impl fmt::Debug for RewriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RewriteError")
            .field("message", &self.message)
            .field("cause", &self.cause.is_some())
            .finish()
    }
}

/// Equal when the messages are: a cause is opaque.
impl PartialEq for RewriteError {
    fn eq(&self, other: &RewriteError) -> bool {
        self.message == other.message
    }
}

impl Eq for RewriteError {}

impl fmt::Display for RewriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rewrite: {}", self.message)
    }
}

impl std::error::Error for RewriteError {}

impl From<HookError> for RewriteError {
    fn from(err: HookError) -> RewriteError {
        RewriteError {
            message: err.message,
            cause: err.payload,
        }
    }
}
