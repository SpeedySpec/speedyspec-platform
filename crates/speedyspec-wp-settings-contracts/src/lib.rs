#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The settings API as the admin API reads it: which options a group may save, the errors a save collects, the
//! sections and fields a settings page registers, and the options table's rows.

mod allowed;
mod error;
mod errors;
mod rows;
mod sections;

pub mod keys;

pub use allowed::{AllowedGroups, AllowedOptions};
pub use error::SettingsApiError;
pub use errors::{SettingsError, SettingsErrors};
pub use rows::{OptionRow, OptionRows};
pub use sections::{RenderedPart, SettingsField, SettingsSection, SettingsSections};
