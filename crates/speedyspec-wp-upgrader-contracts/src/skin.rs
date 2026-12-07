//! The skin the upgraders report to.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_filesystem_contracts::{FsError, Resolved};

use crate::UpgraderError;

/// `WP_Upgrader_Skin`'s calls, as data (Strategy).
///
/// The admin passes its own skin to the [`Upgrader`](crate::Upgrader); the upgrader calls it where the reference
/// calls `$this->skin`. The skin never prints.
pub trait UpgraderSkin {
    /// `WP_Upgrader_Skin::request_filesystem_credentials()`, called by `WP_Upgrader::fs_connect()`.
    ///
    /// The reference's skin calls `request_filesystem_credentials()`, which fires the
    /// `request_filesystem_credentials` filter and `fs_ftp_connection_types`. `None` stands for the `false` that
    /// stops the upgrade.
    fn request_credentials(
        &self,
        error: Option<&FsError>,
        context: &str,
        relaxed: bool,
    ) -> Option<Resolved>;

    /// `WP_Upgrader_Skin::feedback()`: one progress message.
    fn feedback(&self, message: &str);

    /// `WP_Upgrader_Skin::error()`: one error the upgrader reports.
    fn error(&self, error: &UpgraderError);

    /// `WP_Upgrader_Skin::$options['overwrite']`, which `Plugin_Upgrader::check_package()` and
    /// `Theme_Upgrader::check_package()` read: `''`, `update-plugin`, `downgrade-plugin`, `update-theme` or
    /// `downgrade-theme`.
    fn overwrite(&self) -> &str;

    /// `Theme_Upgrader_Skin::$api`: the WordPress.org theme data `Theme_Upgrader` reads, when the skin has it.
    fn api(&self) -> Option<&PhpValue>;

    /// `WP_Upgrader_Skin::hide_process_failed()`: whether the "process failed" error stays hidden.
    fn hide_process_failed(&self, error: &UpgraderError) -> bool;
}
