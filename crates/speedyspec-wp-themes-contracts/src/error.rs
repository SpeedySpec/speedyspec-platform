//! What the theme API reports.

use speedyspec_php_serialize::PhpValue;

/// A `WP_Error` the theme API returns, as data: its code, message and data.
///
/// The codes are WordPress's own strings (for example `theme_not_found`).

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeError {
    /// The `WP_Error` code.
    pub code: String,
    /// The `WP_Error` message, in WordPress's English.
    pub message: String,
    /// The `WP_Error` data, or `null` when it has none.
    pub data: PhpValue,
}
