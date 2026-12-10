//! The comment reads.

use speedyspec_php_serialize::PhpValue;

use crate::{Comment, CommentCounts, CommentError, CommentStatus};

/// Reads over `comment.php` and `class-wp-comment-query.php` (ids and counts only).
pub trait Comments {
    /// `get_comment($id)`: `None` for a comment that does not exist.
    fn get(&self, id: u64) -> Result<Option<Comment>, CommentError>;

    /// `wp_get_comment_status($id)`: `None` where WordPress answers `false`.
    fn status(&self, id: u64) -> Result<Option<CommentStatus>, CommentError>;

    /// `wp_count_comments($post_id)`, after its filter; `None` counts the whole site.
    fn counts(&self, post_id: Option<u64>) -> Result<CommentCounts, CommentError>;

    /// `get_comments( $query )` with the caller's query exactly as the reference writes it (so `pre_get_comments`
    /// callbacks see the same query), answered as the ids of what it finds: the comment edit's subtree check passes
    /// `fields => ids` itself; the Dashboard's Recent Comments passes `number`, `offset` and `status` only and reads
    /// the `WP_Comment` objects.
    fn ids(&self, query: PhpValue) -> Result<Vec<u64>, CommentError>;

    /// `get_comments( array( 'count' => true ) + $query )`.
    fn count(&self, query: PhpValue) -> Result<u64, CommentError>;

    /// `wp_admin_comments_to_empty()`: `SELECT comment_ID FROM {comments} WHERE comment_approved = %s AND %s >
    /// comment_date_gmt`, site-wide, as ints. A read of the comments table, so it lives with the reads.
    fn ids_to_empty(&self, status: &str, before_gmt: &str) -> Result<Vec<u64>, CommentError>;
}
