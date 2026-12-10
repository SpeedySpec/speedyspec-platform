//! The bookmark writes.

use speedyspec_php_serialize::PhpValue;

use crate::BookmarkError;

/// A Repository over `wp-admin/includes/bookmark.php`'s writes. The hooks (`add_link`, `edit_link`, `delete_link`,
/// `deleted_link` and the term hooks) fire inside.
pub trait BookmarkWrites {
    /// `wp_insert_link($linkdata)`: the new id, 0 when nothing was added (no URL).
    fn insert(&self, linkdata: PhpValue) -> Result<u64, BookmarkError>;

    /// `wp_update_link($linkdata)`: keeps the categories when none are given.
    fn update(&self, linkdata: PhpValue) -> Result<u64, BookmarkError>;

    /// `wp_delete_link($id)`: no existence check.
    fn delete(&self, id: u64) -> Result<bool, BookmarkError>;

    /// `wp_set_link_cats($id, $categories)`.
    fn set_categories(&self, id: u64, categories: &[u64]) -> Result<(), BookmarkError>;
}
