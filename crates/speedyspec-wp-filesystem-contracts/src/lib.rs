#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's filesystem API (`get_filesystem_method()`, `WP_Filesystem()`) and the theme and plugin file editor
//! (`wp_edit_theme_plugin_file()`), as ports the admin calls. Secrets (passwords, keys, the loopback cookie) live in
//! [`Secret`], which never prints and never serializes.

mod credentials;
mod editor;
mod error;
mod method;

pub mod keys;

pub use credentials::{ConnectionType, FsConstants, FsCredentials, Resolved, Secret};
pub use editor::{EditError, EditTarget, FileEdit, FileEditor, LoopbackAuth};
pub use error::FsError;
pub use keys::{FILE_EDITOR, FILESYSTEM};
pub use method::{Filesystem, FsContext, FsMethod, Transports};
