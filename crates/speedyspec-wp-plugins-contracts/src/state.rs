//! Whether plugins can run: their requirements, and the plugins paused after a fatal error.

use speedyspec_php_serialize::PhpValue;

use crate::{PluginError, PluginFile};

/// The checks that decide whether a plugin can run (a driving port, apart from [`Plugins`](crate::Plugins) so its
/// implementations and fakes keep compiling).
pub trait PluginState {
    /// `validate_plugin_requirements()`: the plugin's `Requires at least`, `Requires PHP` and `Requires Plugins`
    /// are met.
    ///
    /// Errors, by WordPress's own codes: `plugin_wp_php_incompatible`, `plugin_wp_incompatible`,
    /// `plugin_php_incompatible` and `plugin_missing_dependencies`.
    ///
    /// Hooks inside: `extra_plugin_headers` (through `get_plugin_data()`), and `validate_plugin_requirements` once the
    /// core checks pass.
    fn validate_requirements(&self, file: &PluginFile) -> Result<(), PluginError>;

    /// `validate_active_plugins()`: deactivates every active plugin whose file is invalid, and answers each one
    /// with the error that removed it, keyed by its path.
    ///
    /// Hooks inside: none of its own; it deactivates silently (`deactivate_plugins( $plugin, true )`), so only the
    /// option hooks of the `active_plugins` and `active_sitewide_plugins` writes fire. A throw from one of those
    /// hook callbacks comes back as `Err`, with code [`PHP_ERROR_CODE`](crate::PHP_ERROR_CODE) (a PHP `Error`) or
    /// [`PHP_EXCEPTION_CODE`](crate::PHP_EXCEPTION_CODE) (any other throwable).
    fn validate_active(&self) -> Result<Vec<(String, PluginError)>, PluginError>;

    /// `is_plugin_paused()`: the `_paused_plugins` global is set, the plugin is active, and its slug (the path up to
    /// the first `/`) is in the global.
    ///
    /// Hooks inside: it reads the `_paused_plugins` global, which fires no hook. Its only hooks are the option reads
    /// of `active_plugins` and `active_sitewide_plugins` made by `is_plugin_active()`, which go through the option
    /// filters (`pre_option_*`, `option_*`). A throw from a hook callback comes back as `Err`, with code
    /// [`PHP_ERROR_CODE`](crate::PHP_ERROR_CODE) (a PHP `Error`) or
    /// [`PHP_EXCEPTION_CODE`](crate::PHP_EXCEPTION_CODE) (any other throwable).
    fn is_paused(&self, file: &str) -> Result<bool, PluginError>;

    /// `wp_get_plugin_error()`: the error the `_paused_plugins` global holds under the plugin's slug (the path up to
    /// the first `/`), or `None` (`false`) when there is none. Fires no hook.
    fn error(&self, file: &str) -> Option<PhpValue>;
}
