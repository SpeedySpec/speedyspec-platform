//! The update checks and what they leave in the update transients.

use speedyspec_php_serialize::PhpValue;

/// The counts `wp_get_update_data()['counts']` reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpdateCounts {
    /// Plugins with an update.
    pub plugins: u64,
    /// Themes with an update.
    pub themes: u64,
    /// WordPress core updates.
    pub wordpress: u64,
    /// Translation updates.
    pub translations: u64,
    /// The sum of the four.
    pub total: u64,
}

/// The update checks.
///
/// The transient accessors go through `get_site_transient()` and `delete_site_transient()`, so the
/// `pre_site_transient_{name}` and `site_transient_{name}` filters and the `delete_site_transient_{name}` and
/// `deleted_site_transient` actions run inside them.
pub trait UpdateChecks {
    /// `wp_update_plugins()`.
    ///
    /// Fires `plugins_update_check_locales`, `update_plugins_{$hostname}` for each plugin with an `Update URI`,
    /// and, through `set_site_transient( 'update_plugins' )`, `pre_set_site_transient_update_plugins` and
    /// `set_site_transient_update_plugins`.
    fn check_plugins(&self);

    /// `wp_update_themes()`.
    ///
    /// Fires `themes_update_check_locales`, `update_themes_{$hostname}` for each theme with an `Update URI`, and,
    /// through `set_site_transient( 'update_themes' )`, `pre_set_site_transient_update_themes` and
    /// `set_site_transient_update_themes`.
    fn check_themes(&self);

    /// `get_site_transient( 'update_plugins' )`: the object `wp_update_plugins()` stored, or `None` when `false`.
    fn plugin_updates(&self) -> Option<PhpValue>;

    /// `get_site_transient( 'update_themes' )`: the object `wp_update_themes()` stored, or `None` when `false`.
    fn theme_updates(&self) -> Option<PhpValue>;

    /// `delete_site_transient( 'update_plugins' )`.
    fn forget_plugin_updates(&self);

    /// `wp_get_update_data()['counts']`.
    ///
    /// Reads the `update_plugins`, `update_themes` and core updates (`get_core_updates()`), each only when the current
    /// user can `update_plugins`, `update_themes` or `update_core`, then fires `wp_get_update_data`; the counts are the filtered
    /// ones.
    fn counts(&self) -> UpdateCounts;
}
