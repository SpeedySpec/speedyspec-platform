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

/// What `bulk_edit_posts()` did, by post id.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BulkEditDone {
    /// The posts it updated.
    pub updated: Vec<u64>,
    /// The posts it skipped.
    pub skipped: Vec<u64>,
    /// The posts it left alone because another user holds their lock.
    pub locked: Vec<u64>,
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

    /// `bulk_edit_posts( $post_data )`: `data` is never empty (it carries `_status`, `post`, `post_type` and
    /// `bulk_edit`), and the `bulk_edit_posts` action fires inside. Its own `wp_die()` is [`EditRefused::Died`].
    fn bulk_edit_posts(&self, data: PhpValue) -> Result<BulkEditDone, EditRefused>;

    /// `wp_unique_post_slug( $slug, $post_id, $status, $post_type, $parent )`, its filters inside.
    fn unique_post_slug(
        &self,
        slug: &str,
        post_id: i64,
        status: &str,
        post_type: &str,
        parent: i64,
    ) -> Result<String, PostError>;

    /// `true` adds the `wp_untrash_post_status` filter's `wp_untrash_post_set_previous_status` callback (priority 10,
    /// three arguments); `false` removes it (priority 10).
    fn previous_status_on_untrash(&self, on: bool) -> Result<(), PostError>;

    /// The direct `SELECT ID FROM posts WHERE post_type = %s AND post_status = %s` of `wp_admin_posts_to_empty()`,
    /// in row order.
    fn ids_to_empty(&self, post_type: &str, post_status: &str) -> Result<Vec<u64>, PostError>;

    /// `get_object_term_cache()`, else `wp_get_object_terms()` and `wp_cache_add()` into `{taxonomy}_relationships`:
    /// the term ids, empty on a `WP_Error`.
    fn object_term_ids(&self, post_id: i64, taxonomy: &str) -> Result<Vec<u64>, PostError>;

    /// `get_terms_to_edit( $post_id, $taxonomy )`: `Some("a,b")`, or `None` where it returns `false` or a `WP_Error`.
    fn terms_to_edit(&self, post_id: i64, taxonomy: &str) -> Result<Option<String>, PostError>;
}
