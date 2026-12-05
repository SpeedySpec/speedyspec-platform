//! The comment values: plain objects with no handle and no storage.

/// A comment: `WP_Comment`'s public fields, typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    /// `comment_ID`.
    pub id: u64,
    /// `comment_post_ID`.
    pub post_id: u64,
    /// `comment_author`.
    pub author: String,
    /// `comment_author_email`.
    pub author_email: String,
    /// `comment_author_url`.
    pub author_url: String,
    /// `comment_author_IP`.
    pub author_ip: String,
    /// `comment_date`.
    pub date: String,
    /// `comment_date_gmt`.
    pub date_gmt: String,
    /// `comment_content`.
    pub content: String,
    /// `comment_karma`.
    pub karma: i64,
    /// `comment_approved` as stored: `"0"`, `"1"`, `"spam"`, `"trash"` or `"post-trashed"`.
    pub approved: String,
    /// `comment_agent`.
    pub agent: String,
    /// `comment_type`.
    pub comment_type: String,
    /// `comment_parent`.
    pub parent: u64,
    /// `user_id`.
    pub user_id: u64,
}

/// `wp_get_comment_status()`'s answer; its `false` is `None` where the port returns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentStatus {
    /// `approved`.
    Approved,
    /// `unapproved`.
    Unapproved,
    /// `spam`.
    Spam,
    /// `trash`.
    Trash,
}

impl CommentStatus {
    /// The string WordPress answers.
    pub fn as_str(&self) -> &'static str {
        match self {
            CommentStatus::Approved => "approved",
            CommentStatus::Unapproved => "unapproved",
            CommentStatus::Spam => "spam",
            CommentStatus::Trash => "trash",
        }
    }
}

/// `wp_set_comment_status()`'s `$comment_status`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetStatus {
    /// `approve`.
    Approve,
    /// `hold`.
    Hold,
    /// `spam`.
    Spam,
    /// `trash`.
    Trash,
}

/// `wp_count_comments()`'s answer, after its `wp_count_comments` filter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommentCounts {
    /// `approved`.
    pub approved: u64,
    /// `moderated`.
    pub moderated: u64,
    /// `spam`.
    pub spam: u64,
    /// `trash`.
    pub trash: u64,
    /// `post-trashed`.
    pub post_trashed: u64,
    /// `total_comments`.
    pub total_comments: u64,
    /// `all`.
    pub all: u64,
}
