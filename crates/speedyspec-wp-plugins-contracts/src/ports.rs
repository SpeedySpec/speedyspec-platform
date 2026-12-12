//! The driven ports the plugin implementations call out through: every reach into PHP or unported WordPress.
//!
//! Each port has a key in [`keys`](crate::keys). None needs `Send` or `Sync`: they run in the single-threaded PHP
//! worker, behind an `Rc`.

use std::any::Any;
use std::path::PathBuf;
use std::rc::Rc;

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_filesystem_contracts::Resolved;

use crate::{DeleteOutcome, PluginError, PluginFile};

/// How plugin code failed: what escaped it, kept so the caller can rethrow it as WordPress would end the request.
#[derive(Debug, Clone)]
pub struct CodeFailure {
    /// What kind of failure it was.
    pub kind: CodeFailureKind,
    /// The throwable's or the fatal's message; empty for an `exit`.
    pub message: String,
    /// The thrown object, as the runtime holds it, for the caller to rethrow; `None` for a fatal or an `exit`.
    pub exception: Option<Rc<dyn Any>>,
}

/// The kinds of [`CodeFailure`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeFailureKind {
    /// A PHP `Error` was thrown (a `TypeError`, a call to an undefined function, …).
    Error,
    /// A PHP `Exception` (any other throwable) was thrown.
    Exception,
    /// A fatal error that throws nothing (`E_ERROR`, `E_COMPILE_ERROR`, a parse error in an included file).
    Fatal,
    /// The code called `exit` or `die`.
    Exit,
}

/// The gateway through which plugin PHP runs: `plugin_sandbox_scrape()`, `do_action()` for the activation hooks, and
/// the output buffer `activate_plugin()` opens around them.
pub trait PluginCode {
    /// `ob_start()`: starts capturing what the plugin prints. The capture spans the scrape and the hooks after it.
    fn start_capture(&self);

    /// `ob_get_clean()`: ends the capture [`PluginCode::start_capture`] began and answers what was printed, as
    /// bytes, so non-UTF-8 output stays byte-exact; empty when nothing was.
    fn finish_capture(&self) -> Vec<u8>;

    /// `ob_clean()`: throws away what was captured so far and keeps the capture open. `resume_plugin()` uses it.
    fn discard_capture(&self);

    /// `plugin_sandbox_scrape()`: defines `WP_SANDBOX_SCRAPING`, registers the plugin's real path
    /// (`wp_register_plugin_realpath()`) and `include_once`s the file.
    ///
    /// Hooks inside: the plugin's own load-time code. A fatal, a throwable or an `exit` comes back as a
    /// [`CodeFailure`].
    fn scrape(&self, file: &PluginFile) -> Result<(), CodeFailure>;

    /// `do_action( $hook, ...$args )`, with the failure kept rather than ending the request, so the caller decides
    /// how to rethrow it.
    fn fire(&self, hook: &str, args: Vec<PhpValue>) -> Result<(), CodeFailure>;
}

/// The plugin directories, as WordPress's constants name them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dirs {
    /// `WP_PLUGIN_DIR`.
    pub plugins: PathBuf,
    /// `WPMU_PLUGIN_DIR`.
    pub must_use: PathBuf,
    /// `WP_CONTENT_DIR`.
    pub content: PathBuf,
}

/// What the plugin API reads from, and does to, the rest of WordPress: its constants, the request, the current user
/// and the translations.
pub trait PluginEnvironment {
    /// `WP_PLUGIN_DIR`, `WPMU_PLUGIN_DIR` and `WP_CONTENT_DIR`.
    fn dirs(&self) -> Dirs;

    /// `is_multisite()`.
    fn is_multisite(&self) -> bool;

    /// `current_user_can( 'manage_network_plugins' )`.
    fn can_manage_network_plugins(&self) -> bool;

    /// `wp_get_wp_version()`: the WordPress version.
    fn wp_version(&self) -> String;

    /// `get_bloginfo( 'version' )`: the `global $wp_version`, which plugins can change; for messages.
    /// Compatibility checks use [`wp_version`](Self::wp_version).
    fn bloginfo_version(&self) -> String;

    /// `PHP_VERSION`.
    fn php_version(&self) -> String;

    /// `wp_redirect( add_query_arg( '_error_nonce', wp_create_nonce( $nonce_action ), $redirect ) )`, as
    /// `activate_plugin()` does before it runs the plugin, so a fatal lands on the error screen.
    fn redirect_on_error(&self, redirect: &str, nonce_action: &str);

    /// `$_GET['networkwide'] = 1`, as `activate_plugin()` sets it for a network-wide activation.
    fn mark_network_request(&self);

    /// `time()`.
    fn now(&self) -> i64;

    /// `translate( $text, $domain )`, the core of `__()`.
    fn translate(&self, text: &str, domain: &str) -> String;

    /// `translate_with_gettext_context( $text, $context, $domain )`, the core of `_x()`.
    fn translate_with_context(&self, text: &str, context: &str, domain: &str) -> String;

    /// `_n( $single, $plural, $n, $domain )`.
    fn translate_plural(&self, single: &str, plural: &str, n: i64, domain: &str) -> String;

    /// `esc_url( $url )`, with WordPress's default protocols and the `'display'` context.
    fn esc_url(&self, url: &str) -> String;

    /// `wptexturize( $text )`.
    fn texturize(&self, text: &str) -> String;

    /// `delete_site_transient( 'update_plugins' )`, as `wp_clean_plugins_cache( true )` does.
    fn clear_update_cache(&self);

    /// `esc_url( wp_get_update_php_url() )`. Asked for only when a message needs it, so the `wp_update_php_url`
    /// filter fires only then.
    fn update_php_url(&self) -> String;

    /// `wp_get_update_php_annotation()`, or `None` when it is empty. Asked for only when a message needs it, so the
    /// `wp_update_php_annotation` filter fires only then.
    fn update_php_annotation(&self) -> Option<String>;

    /// `esc_url( admin_url( 'plugins.php' ) )`. Asked for only when a message needs it, so the `admin_url` filter
    /// fires only then.
    fn plugins_admin_url(&self) -> String;

    /// `esc_url( network_admin_url( 'plugins.php' ) )`. Asked for only when a message needs it, so the
    /// `network_admin_url` filter fires only then.
    fn network_plugins_admin_url(&self) -> String;

    /// `wp_get_list_item_separator()`. Asked for only when a message needs it.
    fn list_item_separator(&self) -> String;
}

/// Recovery mode's paused plugins.
pub trait PausedPlugins {
    /// `wp_is_recovery_mode()`.
    fn is_recovery_mode(&self) -> bool;

    /// `$GLOBALS['_paused_plugins']`: each paused plugin's slug and the error that paused it, or `None` when the
    /// global isn't set.
    ///
    /// Hooks inside: none. It reads the plain `_paused_plugins` global, fires no hook and can't throw.
    fn paused(&self) -> Option<Vec<(String, PhpValue)>>;

    /// `wp_paused_plugins()->delete( $extension )`: removes the stored error for the plugin's slug. Answers `false`
    /// outside recovery mode or when the option write fails, and `true` once no error is stored, including when
    /// there was none.
    ///
    /// Hooks inside: none outside recovery mode or when there is no session. Otherwise it reads the
    /// `{session}_paused_extensions` option (the option filters), then calls `delete_option` when the list becomes
    /// empty, or `update_option( …, false )` (the option write hooks). A throw from a hook callback comes back as `Err`, with code
    /// [`PHP_ERROR_CODE`](crate::PHP_ERROR_CODE) (a PHP `Error`) or
    /// [`PHP_EXCEPTION_CODE`](crate::PHP_EXCEPTION_CODE) (any other throwable).
    fn delete(&self, extension: &str) -> Result<bool, PluginError>;
}

/// Why a required plugin is unmet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dependency {
    /// No installed plugin has the slug.
    NotInstalled,
    /// The plugin is installed but not active.
    Inactive,
}

/// `WP_Plugin_Dependencies`, until it is ported.
pub trait PluginDependencies {
    /// `WP_Plugin_Dependencies::initialize()`, then `has_unmet_dependencies()`, `get_dependency_names()` and
    /// `get_dependency_filepath()`: each unmet dependency of the plugin as its slug, its name, and why it is unmet.
    /// Empty when every dependency is met.
    ///
    /// Hooks inside: `wp_plugin_dependencies_slug`, and the dependency site transients it reads. It also fires
    /// `plugins_api` (only on plugins.php or plugin-install.php in the admin), `extra_plugin_headers` (through the
    /// plugin header reads), and the option reads of `is_plugin_inactive()`. A throw from a hook
    /// callback comes back as `Err`, with code [`PHP_ERROR_CODE`](crate::PHP_ERROR_CODE) (a PHP `Error`) or
    /// [`PHP_EXCEPTION_CODE`](crate::PHP_EXCEPTION_CODE) (any other throwable).
    fn unmet(&self, file: &PluginFile) -> Result<Vec<(String, String, Dependency)>, PluginError>;
}

/// The plugin's own translations, loaded so its header can be translated.
pub trait PluginTextDomains {
    /// `is_textdomain_loaded( $domain )`, and when it isn't, `load_plugin_textdomain( $domain, false, $path )` with
    /// the path built from the plugin's directory and its `Domain Path`, as `_get_plugin_data_markup_translate()`
    /// does.
    fn ensure_loaded(&self, domain: &str, file: &PluginFile, domain_path: &str);
}

/// WordPress's own `delete_plugins()`, until the filesystem port replaces it.
pub trait LegacyPluginDeletion {
    /// `delete_plugins( $files )`, its `request_filesystem_credentials` call answered with `credentials`.
    ///
    /// Hooks inside: `request_filesystem_credentials`, `pre_uninstall_plugin`, `uninstall_{plugin}`,
    /// `delete_plugin` and `deleted_plugin`.
    fn delete(&self, files: &[PluginFile], credentials: &Resolved) -> DeleteOutcome;
}
