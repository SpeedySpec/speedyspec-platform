//! The auto-update settings.

use crate::ExtensionKind;

/// The auto-update settings the admin reads.
pub trait AutoUpdates {
    /// `wp_is_auto_update_enabled_for_type()`.
    ///
    /// `WP_Automatic_Updater::is_disabled()` fires `automatic_updater_disabled`; the result then passes through
    /// `plugins_auto_update_enabled` or `themes_auto_update_enabled`.
    fn enabled_for(&self, kind: ExtensionKind) -> bool;

    /// `wp_get_auto_update_message()`: why auto-updates will not run, or when the next one is scheduled.
    ///
    /// `request_filesystem_credentials()` fires `request_filesystem_credentials` and `fs_ftp_connection_types`;
    /// `WP_Automatic_Updater::is_vcs_checkout()` fires `automatic_updates_is_vcs_checkout`;
    /// `wp_next_scheduled()` fires `pre_get_scheduled_event` and `get_scheduled_event`.
    fn message(&self, kind: ExtensionKind) -> String;
}
