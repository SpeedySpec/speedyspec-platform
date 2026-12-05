//! The container keys the posts implementations bind under.

/// [`PageChoices`](crate::PageChoices).
pub const PAGE_CHOICES: &str = "SpeedySpec\\WpPosts\\PageChoices";
/// [`PostFormats`](crate::PostFormats).
pub const POST_FORMATS: &str = "SpeedySpec\\WpPosts\\PostFormats";
/// [`PostWrites`](crate::PostWrites), the posts area's insert port.
pub const POST_WRITES: &str = "SpeedySpec\\WpPosts\\PostWrites";
/// [`Posts`](crate::Posts), the posts area's read port.
pub const POSTS: &str = "SpeedySpec\\WpPosts\\Posts";
/// [`PostQuery`](crate::PostQuery), the `WP_Query` port (already bound server-side).
pub const POST_QUERY: &str = "SpeedySpec\\WpPosts\\PostQuery";
/// [`PostEditing`](crate::PostEditing), the facade over `wp-admin/includes/post.php`.
pub const POST_EDITING: &str = "SpeedySpec\\WpPosts\\PostEditing";
/// [`PostLocks`](crate::PostLocks), the edit-lock port.
pub const POST_LOCKS: &str = "SpeedySpec\\WpPosts\\PostLocks";
