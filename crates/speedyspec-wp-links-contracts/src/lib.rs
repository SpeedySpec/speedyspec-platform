#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The links area as the admin routes use it. [`Bookmarks`] reads, [`BookmarkWrites`] is a Repository over
//! `wp_insert_link`, `wp_update_link`, `wp_delete_link` and `wp_set_link_cats`. [`Bookmark`] is a plain object.
//! The Link Manager switch is not a port: `manage_links` is answered by `map_meta_cap` inside the identity's
//! capability check.

mod bookmark;
mod error;
mod read;
mod write;

pub mod keys;

pub use bookmark::Bookmark;
pub use error::BookmarkError;
pub use read::Bookmarks;
pub use write::BookmarkWrites;
