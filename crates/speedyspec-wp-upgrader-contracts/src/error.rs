//! What the upgraders report.

use speedyspec_php_serialize::PhpValue;

/// A `WP_Error` the upgrader or its skin carries, as data: its code, message and data.
///
/// The codes are WordPress's own strings (for example `fs_unavailable` or `incompatible_archive`).
#[derive(Debug, Clone, PartialEq)]
pub struct UpgraderError {
    /// The `WP_Error` code.
    pub code: String,
    /// The `WP_Error` message, in WordPress's English. It never carries a credential.
    pub message: String,
    /// The `WP_Error` data, or `null` when it has none.
    pub data: PhpValue,
}
