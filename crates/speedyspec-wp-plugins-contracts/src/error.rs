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

/// The `WP_Error` code for a PHP `Error` (a fatal, such as a `TypeError`) that escaped plugin code, as
/// `thrown_error()` in the admin API's extension routes names it.
///
/// The admin API's extension guard reads this code, so it must stay `ss_admin_php_error` (the value of
/// `speedyspec-admin-extensions`' `PHP_ERROR_CODE`).
pub const PHP_ERROR_CODE: &str = "ss_admin_php_error";

/// The `WP_Error` code for a PHP `Exception` (any throwable that is not an `Error`) that escaped plugin code, as
/// `thrown_error()` in the admin API's extension routes names it.
///
/// The admin API's extension guard reads this code, so it must stay `ss_admin_php_exception` (the value of
/// `speedyspec-admin-extensions`' `PHP_EXCEPTION_CODE`).
pub const PHP_EXCEPTION_CODE: &str = "ss_admin_php_exception";
