#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! `Plugin_Upgrader` and `Theme_Upgrader` as an [`Upgrader`] port, the skin they report to as an [`UpgraderSkin`]
//! the admin passes in (Strategy), and the private `upgrader` attachments as [`UploadedPackages`]. Values that
//! WordPress holds as PHP arrays or objects are [`PhpValue`](speedyspec_php_serialize::PhpValue)s.

mod error;
mod packages;
mod skin;
mod upgrader;

pub mod keys;

pub use error::UpgraderError;
pub use keys::{UPGRADER, UPLOADED_PACKAGES};
pub use packages::{PackageError, StoredPackage, UploadedFile, UploadedPackages};
pub use skin::UpgraderSkin;
pub use upgrader::{
    ExtensionKind, InstallOutcome, ItemOutcome, PackageSource, UpgradeOutcome, Upgrader,
};
