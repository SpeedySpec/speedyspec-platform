//! What the plugin API reports.

use speedyspec_php_serialize::PhpValue;

/// A `WP_Error` the plugin API returns, as data: its code, message and data.
///
/// The codes are WordPress's own strings (for example `plugin_not_found`).

#[derive(Debug, Clone, PartialEq)]
pub struct PluginError {
    /// The `WP_Error` code.
    pub code: String,
    /// The `WP_Error` message, in WordPress's English.
    pub message: String,
    /// The `WP_Error` data, or `null` when it has none.
    pub data: PhpValue,
}
