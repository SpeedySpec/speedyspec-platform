#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's plugin API (`get_plugins()`, `validate_plugin()`, `activate_plugin()`, `delete_plugins()` and the
//! rest) as one port the admin calls. A [`PluginFile`] is a plugin path that [`Plugins::validate`] has accepted, so
//! no other method ever sees `../../wp-config.php`.
//!
//! - [`PluginCatalog`] (must-use plugins and drop-ins) and [`PluginState`] (requirements and paused plugins) are
//!   driving ports apart from [`Plugins`], so its implementations and fakes keep compiling.
//! - [`PluginCode`], [`PluginEnvironment`], [`PausedPlugins`], [`PluginDependencies`], [`PluginTextDomains`] and
//!   [`LegacyPluginDeletion`] are the driven ports the implementations call out through, each with a key in
//!   [`keys`].
//! - With the `testing` feature, [`testing`] has an in-memory fake of each; with `conformance`,
//!   [`conformance::plugins_read_suite`] holds the read checks every [`Plugins`] passes.

mod catalog;
#[cfg(feature = "conformance")]
pub mod conformance;
mod error;
mod plugin;
mod ports;
mod state;
#[cfg(feature = "testing")]
pub mod testing;

pub mod keys;

pub use catalog::{Dropin, PluginCatalog};
pub use error::{PHP_ERROR_CODE, PHP_EXCEPTION_CODE, PluginError};
pub use keys::{
    LEGACY_PLUGIN_DELETION, PAUSED_PLUGINS, PLUGIN_CATALOG, PLUGIN_CODE, PLUGIN_DEPENDENCIES,
    PLUGIN_ENVIRONMENT, PLUGIN_STATE, PLUGIN_TEXT_DOMAINS, PLUGINS,
};
pub use plugin::{DeleteOutcome, PluginData, PluginFile, Plugins};
pub use ports::{
    CodeFailure, CodeFailureKind, Dependency, Dirs, LegacyPluginDeletion, MessageContext,
    PausedPlugins, PluginCode, PluginDependencies, PluginEnvironment, PluginTextDomains,
};
pub use state::PluginState;
