#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! `plugins_api()` and `themes_api()`. Their filters let a plugin return any PHP object or array, so the arguments
//! and answers are [`PhpValue`](speedyspec_php_serialize::PhpValue)s, which keep an object apart from an array.

mod directory;
mod error;

pub mod keys;

pub use directory::ExtensionDirectory;
pub use error::DirectoryError;
pub use keys::EXTENSION_DIRECTORY;
