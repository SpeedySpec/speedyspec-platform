#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The comments area as the admin routes use it. [`Comments`] reads, [`CommentWrites`] is a Repository over
//! `comment.php`'s writes (each fires its own hooks inside), and [`CommentTemplates`] is the template functions the
//! Dashboard row calls. [`Comment`] is a plain object: no handle, no storage.

mod comment;
mod error;
mod read;
mod template;
mod write;

pub mod keys;

pub use comment::{Comment, CommentCounts, CommentStatus, SetStatus};
pub use error::{CommentError, CommentWriteError};
pub use read::Comments;
pub use template::CommentTemplates;
pub use write::CommentWrites;
