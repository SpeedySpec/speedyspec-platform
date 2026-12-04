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
