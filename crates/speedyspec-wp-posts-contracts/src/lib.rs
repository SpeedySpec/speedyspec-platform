#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's post contracts: the post entity and its values, the post type and post status names and resolved
//! values, the read surface ([`Posts`]), the write surface ([`PostWrites`]), the errors and the ports.

mod choices;
#[cfg(feature = "conformance")]
pub mod conformance;
mod editing;
mod entity;
mod error;
mod keys;
mod ports;
mod read;
mod row;
mod unported;
mod values;
mod write;

pub use choices::{PageChoice, PageChoices, PostFormats};
pub use editing::{BulkEditDone, EditRefused, PostEditing, PostLocks};
pub use entity::Post;
pub use error::{PostError, PostTypeError, PostWriteError};
pub use keys::{
    PAGE_CHOICES, POST_EDITING, POST_FORMATS, POST_LOCKS, POST_QUERY, POST_WRITES, POSTS,
};
pub use ports::{
    BadSlugs, Clock, CommentStatusRow, CurrentPost, PageRow, PostCommentStatuses, PostQuery,
    PostReader, PostRepository, PostStatuses, PostTypeSupports, PostTypes, RewriteContext,
    SlugTruncation, TitleSanitizer, Translator,
};
pub use read::{Filter, LastPostField, MimeFilter, PostRef, PostTypeArg, Posts, Timezone};
pub use row::{ColumnFormat, INT_FIELDS, PostRow, RowValue, WriteOutcome, column_format};
pub use unported::{
    AdminMenu, Charset, Comments, Revisions, Rewrite, SiteUrls, Taxonomy, Theme, UploadDir,
    Uploads, Users,
};
pub use values::{
    CommentStatus, MimeType, PingStatus, PostDate, PostDateTime, PostId, PostParent,
    PostStatusName, PostStatusObject, PostType, PostTypeName, Slug,
};
pub use write::{PostArg, PostObject, PostReturn, PostWrites, WriteResult};
