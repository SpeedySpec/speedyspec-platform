//! The `WP_Error` values a users operation answers.

use speedyspec_php_serialize::PhpValue;

/// A `WP_Error` WordPress answers as a value, not a failure: `user_does_not_exist` (`remove_user_from_blog()`),
/// `user_cannot_be_added` (`add_user_to_blog()`) and, in later releases, the write errors.
#[derive(Debug, Clone, PartialEq)]
pub struct UserWriteError {
    /// The error code.
    pub code: String,
    /// The message, translated.
    pub message: String,
    /// The error's data, `null` when none.
    pub data: PhpValue,
}
