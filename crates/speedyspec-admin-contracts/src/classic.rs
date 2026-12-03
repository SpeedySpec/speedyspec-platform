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
    /// `wp_admin_enter_screen()`. `Err(Handler { code: "ss_admin_screen_failed", message, status: 500 })` when a
    /// `current_screen` callback failed (everything already restored); `Err(Unavailable { area: "screen" })` when
    /// no Screens is bound.
    fn enter_screen(
        &self,
        entry: &ScreenEntry,
        post: Option<&FormPost>,
    ) -> Result<Box<dyn ScreenScope>, AdminError>;
}

/// A screen being rendered; dropping it restores what entering it changed (Memento).
pub trait ScreenScope {
    /// Runs `hook`, keeping its output.
    fn do_action(&self, hook: &str, args: &[Value]) -> Result<String, Interrupted>;
    /// `_wp_admin_capture_action( $hook, $args, $skip )`: runs `hook`, each callback captured on its own, except the
    /// callbacks `skip` names (`function` or `Class::method`, as `_wp_admin_callback_name()` names them), which do not
    /// run.
    fn capture_action(&self, hook: &str, args: &[Value], skip: &[&str]) -> Vec<CapturedOutput>;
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
    /// `$_registered_pages` and `get_plugin_page_hookname( page, parent )`.
    fn plugin_page_hook(&self, page: &str) -> Option<String>;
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
