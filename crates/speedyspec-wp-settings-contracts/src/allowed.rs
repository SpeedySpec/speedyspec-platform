//! The option groups a settings save may write.

use crate::SettingsApiError;

/// Option group => option names, in registration order. Not named `OptionGroups`: that is a trait in
/// `speedyspec-wp-options`.
pub type AllowedGroups = Vec<(String, Vec<String>)>;

/// The allowed options (`$allowed_options`, once `$whitelist_options`).
pub trait AllowedOptions {
    /// `wp_get_allowed_options()`: the groups after the `allowed_options` filter.
    fn allowed_options(&self) -> Result<AllowedGroups, SettingsApiError>;

    /// `_wp_admin_classic_allowed_options()`: the same groups without the REST-only registrations.
    fn classic_allowed_options(&self) -> Result<AllowedGroups, SettingsApiError>;
}
