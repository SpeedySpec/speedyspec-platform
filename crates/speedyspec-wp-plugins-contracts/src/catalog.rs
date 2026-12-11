//! The plugins that live outside the plugins directory: must-use plugins and drop-ins.

use crate::PluginData;

/// One row of `_get_dropins()`: a drop-in file WordPress knows, what it does, and the constant that turns it on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dropin {
    /// The file name under `WP_CONTENT_DIR`, such as `advanced-cache.php`.
    pub file: String,
    /// What the drop-in does, such as `Advanced caching plugin.` (`_get_dropins()`'s first column, untranslated).
    pub description: String,
    /// The constant that must be true for the drop-in to load, such as `WP_CACHE`; `None` when it always loads
    /// (`_get_dropins()`'s `true`).
    pub constant: Option<String>,
}

/// The must-use plugins and drop-ins, as the plugins screen lists them (a driving port, apart from
/// [`Plugins`](crate::Plugins) so its implementations and fakes keep compiling).
pub trait PluginCatalog {
    /// `get_mu_plugins()`: the `.php` files directly in `WPMU_PLUGIN_DIR`, with their headers, sorted by name.
    ///
    /// Hooks inside: `extra_plugin_headers` (through `get_plugin_data()`'s header read) for each file.
    fn must_use(&self) -> Vec<PluginData>;

    /// `get_dropins()`: the drop-ins `_get_dropins()` names that exist in `WP_CONTENT_DIR`, with their headers.
    ///
    /// Hooks inside: `extra_plugin_headers` for each file.
    fn dropins(&self) -> Vec<PluginData>;

    /// `_get_dropins()`: every drop-in WordPress knows, with the multisite rows (`sunrise.php`, `blog-deleted.php`,
    /// `blog-inactive.php`, `blog-suspended.php`) only when the site is a multisite. Fires no hook.
    fn dropin_table(&self) -> Vec<Dropin>;
}
