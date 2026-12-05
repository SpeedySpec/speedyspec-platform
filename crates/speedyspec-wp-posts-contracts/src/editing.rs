//! Post editing from the admin: the ports over `wp-admin/includes/post.php`.

use speedyspec_php_serialize::PhpValue;

use crate::{PostError, PostObject};

/// Why `edit_post()` refused: the reference dies, or returns a `WP_Error`.
#[derive(Debug, Clone, PartialEq)]
pub enum EditRefused {
    /// `wp_die()` was called.
    Died {
        /// The die message.
        message: String,
        /// The HTTP status of the die.
        status: u16,
    },
    /// A `WP_Error` came back.
    Error {
        /// The error code.
        code: String,
        /// The error message.
        message: String,
        /// The HTTP status in the error data, when there is one.
        status: Option<u16>,
    },
}

/// The post edit locks (`wp_check_post_lock()`, `wp_set_post_lock()`).
pub trait PostLocks {
    /// `wp_check_post_lock()`: the id of the other user holding the lock, when one does.
    fn check(&self, post_id: i64) -> Result<Option<u64>, PostError>;

    /// `wp_set_post_lock()`: the stored `(time, user)`, or `None` when nothing was set.
    fn set(&self, post_id: i64) -> Result<Option<(i64, u64)>, PostError>;
}

/// The facade over `wp-admin/includes/post.php`.
pub trait PostEditing {
    /// `edit_post()`: saves the posted data and answers the post id.
    fn edit_post(&self, data: PhpValue) -> Result<i64, EditRefused>;

    /// `get_default_post_to_edit()`: the draft the editor opens, created when `create` is set.
    fn default_post_to_edit(&self, post_type: &str, create: bool) -> Result<PostObject, PostError>;
}
