//! The comment template functions the Dashboard row uses.

use crate::CommentError;

/// The reads of `comment-template.php` the Dashboard row uses. Their filters fire inside.
pub trait CommentTemplates {
    /// `get_comment_author($id)`.
    fn author(&self, id: u64) -> Result<String, CommentError>;

    /// `get_comment_author_url($id)`.
    fn author_url(&self, id: u64) -> Result<String, CommentError>;

    /// `get_comment_author_link($id)`.
    fn author_link(&self, id: u64) -> Result<String, CommentError>;

    /// `get_comment_excerpt($id)`.
    fn excerpt(&self, id: u64) -> Result<String, CommentError>;

    /// `get_comment_class($classes, $id)`.
    fn classes(&self, classes: &[String], id: u64) -> Result<Vec<String>, CommentError>;

    /// `get_comment_link($id)`.
    fn link(&self, id: u64) -> Result<String, CommentError>;
}
