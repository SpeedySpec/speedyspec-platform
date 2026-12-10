//! The write-side ports: the `$_POST` scope, bulk actions and the privacy steps. The PHP adapter implements them.

use std::collections::BTreeMap;

use speedyspec_operation_contracts::Value;

use crate::AdminError;

/// `_wp_admin_rest_write()`: runs `write` with `$_POST` empty and `$_REQUEST` = `$_GET`, restores both after.
///
/// A `wp_die()` inside becomes `Err(Handler { code: "{prefix}_write_died", message: text, status: the die's or 500 })`;
/// a PHP exception becomes `Err(Handler { code: "{prefix}_write_failed", message: "An error has occurred. Please
/// reload the page and try again.", status: 500 })`. Errors `write` itself returns pass through unchanged.
pub trait WriteScope {
    fn run(
        &self,
        prefix: &str,
        write: &mut dyn FnMut() -> Result<Value, AdminError>,
    ) -> Result<Value, AdminError>;

    /// `_wp_admin_without_posted_body()`: the `$_POST`/`$_REQUEST` Memento with no die capture. Posts and media
    /// call it; terms and links call [`WriteScope::run`]; comment writes call neither, as the reference.
    fn without_posted_body(
        &self,
        write: &mut dyn FnMut() -> Result<Value, AdminError>,
    ) -> Result<Value, AdminError>;
}

/// `_wp_admin_die_as_error()`: runs `write` with every `wp_die_*_handler` replaced at `PHP_INT_MAX` and output
/// buffered and discarded. A `wp_die()` inside becomes `Err(Handler { code, message: the die's message with tags
/// stripped, status: the die's response when >= 400, else default_status })`. Other errors pass through.
pub trait DieCapture {
    fn run(
        &self,
        code: &str,
        default_status: u16,
        write: &mut dyn FnMut() -> Result<Value, AdminError>,
    ) -> Result<Value, AdminError>;

    /// The bracket of `WP_REST_Admin_Media_Controller::upload_item()`: as [`DieCapture::run`], but the die handlers
    /// are put back once the last `wp_handle_upload_prefilter` callback ran (the capture's own, at `PHP_INT_MAX`), so
    /// only a prefilter's `wp_die()` (`check_upload_size()` over the quota) is caught; a later one is WordPress's own.
    /// A caught die becomes `Err(Handler { code, message, status: the die's response when >= 400, else
    /// default_status })`, its message raw (markup kept, for the caller's one text pass) without the trailing
    /// `<a href="javascript:history.go(-1)">…</a>` Back link. `$_POST` and `$_FILES` are left alone; output is
    /// buffered and discarded. Other errors pass through.
    fn run_until_prefilters(
        &self,
        code: &str,
        default_status: u16,
        write: &mut dyn FnMut() -> Result<Value, AdminError>,
    ) -> Result<Value, AdminError>;
}

/// What a bulk action ended with.
#[derive(Clone, Debug, PartialEq)]
pub struct BulkOutcome {
    /// The filter's return.
    pub result: Value,
    /// The first `wp_redirect()` location a handler asked for, if any.
    pub redirect: Option<String>,
}

/// `wp_admin_bulk_in_screen()` with the reference's `handle_bulk_actions-{screen}` call inside: enters the classic
/// screen with `query`, sets `REQUEST_URI` to the screen's request URI while each handler runs, arms the
/// `wp_redirect` guard per handler (first location wins), applies `handle_bulk_actions-{screen_id}` with `args`,
/// and restores everything.
///
/// A `current_screen` callback that fails while the screen is set (`_wp_admin_capture_value()` in the reference) is
/// logged, its output discarded, and the hook still runs. `Err(Unavailable { area: "screen" })` only when no
/// `Screens` is bound.
pub trait BulkActions {
    fn run(
        &self,
        screen_id: &str,
        query: &BTreeMap<String, String>,
        args: &[Value],
    ) -> Result<BulkOutcome, AdminError>;

    /// `wp_admin_bulk_in_screen( $screen_id, $run, $query, $hook_name )` itself: enters the classic screen
    /// (`current_screen` fires), runs `run`, restores. `run` applies the plugin filter only by calling
    /// [`BulkHandlers::apply`], so core actions run in the screen without the filter, as the reference. The
    /// redirect captured from a handler wins over a value `run` returned, not over a failure that would have thrown
    /// (the reference's `try`/`finally` has no `catch`); `Err` only when the screen could not be entered
    /// (`ss_admin_screen_failed`).
    ///
    /// `query` is ordered (a slice), unlike [`BulkActions::run`], which keeps its `BTreeMap`; `run` is
    /// `in_screen` whose closure calls `apply` once.
    fn in_screen(
        &self,
        screen_id: &str,
        query: &[(String, String)],
        hook_name: Option<&str>,
        run: &mut dyn FnMut(&dyn BulkHandlers) -> Result<Value, AdminError>,
    ) -> Result<BulkRun, AdminError>;
}

/// The isolated `handle_bulk_actions-{screen}` (or `hook_name`) filter, applied inside [`BulkActions::in_screen`].
pub trait BulkHandlers {
    /// Applies the filter with `args`. A `WP_Error` return is `Err(Handler { .. })` with its code, its message and its
    /// data's `status`, else 400 (as `_wp_admin_rest_text_error()` gives it).
    fn apply(&self, args: &[Value]) -> Result<Value, AdminError>;
}

/// What [`BulkActions::in_screen`] ended with.
#[derive(Clone, Debug, PartialEq)]
pub struct BulkRun {
    /// What the closure returned.
    pub result: Result<Value, AdminError>,
    /// The redirect captured from a handler; it wins over an `Ok` result, never over an `Err` one.
    pub redirect: Option<String>,
}

/// How an exporter or eraser step ended (`_wp_admin_privacy_rest_step()`).
#[derive(Clone, Debug, PartialEq)]
pub enum StepEnd {
    /// The step returned an array.
    Answered(Value),
    /// The step returned a `WP_Error`: its message and its data.
    Refused { message: String, data: Value },
    /// It ended with `wp_send_json*()`, found by `_wp_admin_privacy_sent_json()`.
    Sent { success: bool, data: Value },
    /// Any other `wp_die()`; the message may be empty.
    Died { message: String },
}

/// Runs `step` as `admin-ajax.php` runs a step: `wp_doing_ajax` true, a throwing `wp_die_ajax_handler`, output
/// buffered; all removed after, however it ended. A PHP exception the step did not throw itself is re-thrown
/// (`Err`).
pub trait PrivacyStep {
    fn run(&self, step: &mut dyn FnMut() -> Result<Value, StepEnd>) -> Result<StepEnd, AdminError>;
}
