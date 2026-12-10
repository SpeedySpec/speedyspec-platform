//! The comment writes.

use speedyspec_php_serialize::PhpValue;

use crate::{CommentWriteError, SetStatus};

/// A Repository over `comment.php`'s writes. Each fires its own hooks inside.
pub trait CommentWrites {
    /// `wp_set_comment_status($id, $status, $wp_error)`.
    fn set_status(
        &self,
        id: u64,
        status: SetStatus,
        wp_error: bool,
    ) -> Result<bool, CommentWriteError>;

    /// `wp_trash_comment($id)`.
    fn trash(&self, id: u64) -> Result<bool, CommentWriteError>;

    /// `wp_untrash_comment($id)`.
    fn untrash(&self, id: u64) -> Result<bool, CommentWriteError>;

    /// `wp_spam_comment($id)`.
    fn spam(&self, id: u64) -> Result<bool, CommentWriteError>;

    /// `wp_unspam_comment($id)`.
    fn unspam(&self, id: u64) -> Result<bool, CommentWriteError>;

    /// `wp_delete_comment($id, $force)`: trashes when `force` is false and the trash is on.
    fn delete(&self, id: u64, force: bool) -> Result<bool, CommentWriteError>;

    /// `wp_update_comment($data, true)`: 0 or 1.
    fn update(&self, data: PhpValue) -> Result<u8, CommentWriteError>;

    /// `wp_new_comment($data, true)`: the new id, 0 for a falsy answer.
    fn insert_new(&self, data: PhpValue) -> Result<u64, CommentWriteError>;

    /// `wp_defer_comment_counting($defer)`; `false` flushes the deferred counts.
    fn defer_counting(&self, defer: bool) -> Result<(), CommentWriteError>;
}
