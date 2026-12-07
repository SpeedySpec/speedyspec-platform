//! The upgrader port and its outcomes.

use std::collections::BTreeMap;
use std::path::PathBuf;

use speedyspec_php_serialize::PhpValue;

use crate::{UpgraderError, UpgraderSkin};

/// Which kind of extension an operation is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtensionKind {
    /// A plugin.
    Plugin,
    /// A theme.
    Theme,
}

/// Where a package to install comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageSource {
    /// A URL `WP_Upgrader::download_package()` downloads.
    Url(String),
    /// A file already on disk (an uploaded package).
    Local(PathBuf),
}

/// What happened to one item of a `bulk_upgrade()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemOutcome {
    /// The item is already current: `bulk_upgrade()` reported `up_to_date`.
    UpToDate,
    /// The item was upgraded.
    Updated {
        /// `$result['destination_name']`: the directory the extension now lives in.
        destination_name: String,
    },
    /// The item failed; the skin has the reason.
    Failed,
}

/// The outcome of `bulk_upgrade([$item])`.
#[derive(Debug, Clone, PartialEq)]
pub struct UpgradeOutcome {
    /// Per item (the plugin file or the theme stylesheet), what `bulk_upgrade()` returned for it.
    pub items: BTreeMap<String, ItemOutcome>,
    /// `$skin->result` when it is a `WP_Error`.
    pub skin_result: Option<UpgraderError>,
    /// `false` when `bulk_upgrade()` returned `false` (the filesystem could not be reached).
    pub connected: bool,
}

/// The outcome of `install( $package, ['overwrite_package' => …] )`.
#[derive(Debug, Clone, PartialEq)]
pub struct InstallOutcome {
    /// `true === $result`.
    pub installed: bool,
    /// `$skin->result` when it is a `WP_Error`.
    pub skin_result: Option<UpgraderError>,
    /// The `WP_Error` `check_package()` left on `upgrader_source_selection`.
    pub source_selection_error: Option<UpgraderError>,
    /// `plugin_info()` (the plugin file) or `theme_info()` (the stylesheet).
    pub item: Option<String>,
    /// `$upgrader->result['destination_name']`.
    pub destination_name: Option<String>,
    /// `new_plugin_data` or `new_theme_data`.
    pub new_data: Option<PhpValue>,
}

/// `Plugin_Upgrader` and `Theme_Upgrader`.
///
/// Inside every method run the hooks of `WP_Upgrader::run()`: `upgrader_pre_download`, `upgrader_package_options`,
/// `upgrader_pre_install`, `upgrader_source_selection`, `upgrader_clear_destination`, `upgrader_post_install`,
/// `upgrader_install_package_result` and `upgrader_process_complete`.
pub trait Upgrader {
    /// `Plugin_Upgrader::bulk_upgrade( $files )`.
    ///
    /// Adds `upgrader_clear_destination` (`delete_old_plugin`) and `upgrader_source_selection` (`check_package`)
    /// for the duration, cleans the plugins cache (`wp_clean_plugins_cache()`, which clears the `update_plugins`
    /// transient) and fires `upgrader_process_complete` with `action` `update`, `type` `plugin`, `bulk` `true`.
    fn upgrade_plugins(&self, files: &[String], skin: &dyn UpgraderSkin) -> UpgradeOutcome;

    /// `Theme_Upgrader::bulk_upgrade( $stylesheets )`.
    ///
    /// Adds `upgrader_pre_install` (`current_before`), `upgrader_post_install` (`current_after`),
    /// `upgrader_clear_destination` (`delete_old_theme`) and `upgrader_source_selection` (`check_package`) for the
    /// duration, cleans the themes cache (`wp_clean_themes_cache()`) and fires `upgrader_process_complete` with
    /// `action` `update`, `type` `theme`, `bulk` `true`.
    fn upgrade_themes(&self, stylesheets: &[String], skin: &dyn UpgraderSkin) -> UpgradeOutcome;

    /// `Plugin_Upgrader::install( $package, [ 'overwrite_package' => … ] )`.
    ///
    /// Adds `upgrader_source_selection` (`check_package`) and, for the cache, `upgrader_process_complete`
    /// (`wp_clean_plugins_cache`, priority 9). When the install succeeds with `overwrite` set it fires
    /// `upgrader_overwrote_package` with the package, the new plugin data and `plugin`.
    fn install_plugin(
        &self,
        source: &PackageSource,
        overwrite: &str,
        skin: &dyn UpgraderSkin,
    ) -> InstallOutcome;

    /// `Theme_Upgrader::install( $package, [ 'overwrite_package' => … ] )`.
    ///
    /// Adds `upgrader_source_selection` (`check_package`), `upgrader_post_install` (`check_parent_theme_filter`)
    /// and `upgrader_process_complete` (`wp_clean_themes_cache`, priority 9). When the install succeeds with
    /// `overwrite` set it fires `upgrader_overwrote_package` with the package, the new theme data and `theme`.
    fn install_theme(
        &self,
        source: &PackageSource,
        overwrite: &str,
        skin: &dyn UpgraderSkin,
    ) -> InstallOutcome;

    /// `$upgrader->strings['up_to_date']`, set by `upgrade_strings()` of `Plugin_Upgrader` or `Theme_Upgrader`.
    fn strings_up_to_date(&self, kind: ExtensionKind) -> String;
}
