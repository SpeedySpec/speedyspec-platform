#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The update checks (`wp_update_plugins()`, `wp_update_themes()` and the `update_plugins` and `update_themes`
//! site transients) and the auto-update settings the admin reads. The transients hold PHP objects, so they are
//! [`PhpValue`](speedyspec_php_serialize::PhpValue)s.

mod auto;
mod checks;

pub mod keys;

pub use auto::AutoUpdates;
pub use checks::{UpdateChecks, UpdateCounts};
pub use keys::{AUTO_UPDATES, UPDATE_CHECKS};
pub use speedyspec_wp_upgrader_contracts::ExtensionKind;
