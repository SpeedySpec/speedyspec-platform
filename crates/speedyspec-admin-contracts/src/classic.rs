//! The classic admin's ports: the screen environment and the menu and page globals. The PHP adapter implements them.

use std::collections::BTreeMap;

use speedyspec_operation_contracts::Value;

use crate::{AdminError, AdminPath, CapturedAssets};

/// The screen a classic request runs as (`wp_admin_enter_screen()`'s input).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenEntry {
    pub screen_id: String,
    pub query: BTreeMap<String, String>,
    pub pagenow: Option<String>,
    pub hook_suffix: Option<String>,
    pub plugin_page: Option<String>,
    pub title: Option<String>,
    pub parent_file: Option<String>,
    pub submenu_file: Option<String>,
    pub typenow: Option<String>,
    /// `$page_hook`: a plugin page's hook, as `wp-admin/admin.php` sets it (`None` leaves the global as it is).
    pub page_hook: Option<String>,
}

/// Output a screen printed, and whether it was an error notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedOutput {
    pub html: String,
    pub error: bool,
}

/// Why a hook did not return normally.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Interrupted {
    /// `wp_redirect()` and exit.
    Redirect { location: String, status: u16 },
    /// `wp_die()`.
    Died { message: String, status: u16 },
    /// A bare `exit`.
    Exited,
}

/// A posted form: form-encoded pairs, unslashed, and the query string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormPost {
    pub fields: Vec<(String, String)>,
    pub query: BTreeMap<String, String>,
}

/// Sets a classic screen up (the port the PHP adapter implements).
pub trait ClassicEnvironment {
    /// `wp_admin_enter_screen()` up to `set_current_screen()`: the request's globals, superglobals and `$_SERVER`
    /// keys set as the screen's, with no current screen yet (`wp-admin/admin.php`'s state when it fires `admin_init`).
    /// [`ScreenScope::set_screen`] sets the screen. Entering needs no Screens (a request that sets no screen, such as
    /// `wp-admin/admin-post.php`, runs without one); `set_screen` answers `Err(Unavailable { area: "screen" })` when
    /// none is bound, so a caller that needs a screen refuses before entering, or plugin code (`admin_init`) runs
    /// first. Dropping the scope puts everything back.
    fn enter(
        &self,
        entry: &ScreenEntry,
        post: Option<&FormPost>,
    ) -> Result<Box<dyn ScreenScope>, AdminError>;

    /// `wp_admin_enter_screen()`: [`ClassicEnvironment::enter`], then [`ScreenScope::set_screen`].
    /// `Err(Handler { code: "ss_admin_screen_failed", message, status: 500 })` when a `current_screen` callback
    /// failed (everything already restored); `Err(Unavailable { area: "screen" })` when no Screens is bound.
    fn enter_screen(
        &self,
        entry: &ScreenEntry,
        post: Option<&FormPost>,
    ) -> Result<Box<dyn ScreenScope>, AdminError> {
        let scope = self.enter(entry, post)?;
        scope.set_screen()?;
        Ok(scope)
    }
}

/// A screen being rendered; dropping it restores what entering it changed (Memento).
pub trait ScreenScope {
    /// `set_current_screen()`: the entry's screen made current (`current_screen` fires).
    /// `Err(Unavailable { area: "screen" })` when no Screens is bound; `Err(Handler { code: "ss_admin_screen_failed", message, status: 500 })` when a `current_screen` callback failed
    /// or exited; the caller drops the scope.
    fn set_screen(&self) -> Result<(), AdminError>;
    /// Runs `hook`, keeping its output.
    fn do_action(&self, hook: &str, args: &[Value]) -> Result<String, Interrupted>;
    /// `_wp_admin_capture_action( $hook, $args, $skip )`: runs `hook`, each callback captured on its own, except the
    /// callbacks `skip` names (`function` or `Class::method`, as `_wp_admin_callback_name()` names them), which do not
    /// run.
    fn capture_action(&self, hook: &str, args: &[Value], skip: &[&str]) -> Vec<CapturedOutput>;
    /// [`ScreenScope::capture_action`] as a step of `wp-admin/admin.php` runs an action: each callback captured on its
    /// own, skipping none, but a callback's `wp_die()`, `wp_redirect()` or `exit` ends the action there, as it ends the
    /// request in WordPress. The callbacks captured before it, and why it stopped.
    fn capture_action_stopping(
        &self,
        hook: &str,
        args: &[Value],
    ) -> (Vec<CapturedOutput>, Option<Interrupted>);
    /// `wp_admin_capture_assets()`: the scripts and styles `run` enqueues.
    fn capture_assets(&self, run: &mut dyn FnMut()) -> CapturedAssets;
    /// `do_action( $page_hook )`, buffered.
    fn call_page(&self, hook_suffix: &str) -> Result<String, Interrupted>;
    /// Whether a callback run in this scope (or a page's screen callback) called `exit`: the request is ending, and
    /// nothing may call into PHP any more until it has.
    fn exited(&self) -> bool;
}

/// The classic admin's menu and page globals, implemented by speedyspec-admin-php.
pub trait ClassicAdmin {
    /// The page hook of plugin page `page` (`$_GET['page']`) as `wp-admin/admin.php` finds it for `typenow` (`""` for
    /// none): `get_plugin_page_hook( plugin_basename( page ), 'admin.php' )` (or `'admin.php?post_type=' . typenow`),
    /// else `get_plugin_page_hook( $plugin_page, $plugin_page )`; `None` when the page has no callback.
    fn plugin_page_hook(&self, page: &str, typenow: &str) -> Option<String>;
    /// `user_can_access_admin_page()`.
    fn user_can_access(&self, page: &AdminPath, user: Option<u64>) -> bool;
    /// `get_admin_page_title()`.
    fn page_title(&self) -> String;
    /// `get_admin_page_parent()`.
    fn page_parent(&self) -> Option<String>;
    /// `wp_admin_resolve_legacy_page()`.
    fn resolve_legacy(&self, path: &str, user: Option<u64>) -> Option<Value>;
    /// `_wp_admin_importer_screen()` over `$wp_importers`.
    fn importer_screen(&self, path: &str) -> Option<Value>;
}
