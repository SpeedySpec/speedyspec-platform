#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's plugin API (`get_plugins()`, `validate_plugin()`, `activate_plugin()`, `delete_plugins()` and the
//! rest) as one port the admin calls. A [`PluginFile`] is a plugin path that [`Plugins::validate`] has accepted, so
//! no other method ever sees `../../wp-config.php`.

mod error;
mod plugin;

pub mod keys;

pub use error::PluginError;
pub use keys::PLUGINS;
pub use plugin::{DeleteOutcome, PluginData, PluginFile, Plugins};
