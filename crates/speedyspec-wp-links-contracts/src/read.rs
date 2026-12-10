//! The bookmark reads.

use crate::{Bookmark, BookmarkError};

/// Reads over `bookmark.php`.
pub trait Bookmarks {
    /// `get_bookmark( $id, OBJECT, 'raw' )`: `None` for a link that does not exist.
    fn get(&self, id: u64) -> Result<Option<Bookmark>, BookmarkError>;
}
