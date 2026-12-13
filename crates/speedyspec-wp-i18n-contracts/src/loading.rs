//! The ports the text domain loading functions (`load_textdomain()`, `load_plugin_textdomain()`,
//! `load_theme_textdomain()`, `load_default_textdomain()`) depend on.

use crate::locale::PortError;

/// WordPress's `$wp_textdomain_registry` (`WP_Textdomain_Registry`), for Rust callers.
pub trait TextDomainRegistry {
    /// `get( $domain, $locale )`: the directory (with a trailing slash) holding the domain's files for the locale.
    /// `None` is PHP's `false`.
    fn get(&self, domain: &str, locale: &str) -> Result<Option<String>, PortError>;

    /// `has( $domain )`: whether a path or a locale directory is registered for the domain.
    fn has(&self, domain: &str) -> Result<bool, PortError>;

    /// `set( $domain, $locale, $path )`: registers the directory for the domain and locale; `None` is PHP's `false`
    /// (the domain has no files for the locale).
    fn set(&self, domain: &str, locale: &str, path: Option<&str>) -> Result<(), PortError>;

    /// `set_custom_path( $domain, $path )`: registers the directory `load_plugin_textdomain()` and
    /// `load_theme_textdomain()` were given.
    fn set_custom_path(&self, domain: &str, path: &str) -> Result<(), PortError>;

    /// `get_language_files_from_path( $path )`: the translation files (`.mo` and `.l10n.php`) found in the directory.
    fn language_files_from_path(&self, path: &str) -> Result<Vec<String>, PortError>;
}

/// The active theme's directories: `get_template_directory()` and `get_stylesheet_directory()`, as the loading
/// functions use them.
pub trait ThemeDirectories {
    /// `get_template_directory()`: the absolute path of the parent theme's directory, without a trailing slash.
    fn template(&self) -> Result<String, PortError>;

    /// `get_stylesheet_directory()`: the absolute path of the active theme's directory (the child's, when there is
    /// one), without a trailing slash.
    fn stylesheet(&self) -> Result<String, PortError>;
}

/// The conditions `load_default_textdomain()` decides on.
pub trait LoadContext {
    /// `is_multisite()`.
    fn is_multisite(&self) -> Result<bool, PortError>;

    /// `WP_INSTALLING_NETWORK`.
    fn installing_network(&self) -> Result<bool, PortError>;

    /// `is_admin() || wp_installing() || WP_REPAIRING || doing_action( 'wp_maybe_auto_update' )`: whether the admin
    /// strings are wanted.
    fn admin_strings_wanted(&self) -> Result<bool, PortError>;

    /// `is_network_admin()`.
    fn is_network_admin(&self) -> Result<bool, PortError>;

    /// `WP_LANG_DIR`.
    fn lang_dir(&self) -> Result<String, PortError>;
}

/// The notices the loading functions raise, as WordPress's support functions do.
pub trait Notices {
    /// `_doing_it_wrong( $function, $message, $version )`.
    fn doing_it_wrong(&self, function: &str, message: &str, version: &str)
    -> Result<(), PortError>;

    /// `_deprecated_argument( $function, $version )`.
    fn deprecated_argument(&self, function: &str, version: &str) -> Result<(), PortError>;
}
