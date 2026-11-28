//! The checks every query implementation passes, so the server's and a PHP twin's answers agree.
//!
//! The suites exist and are callable, but hold no cases yet: the cases are recorded from WordPress 7.2 with
//! their exact SQL and arrive with the implementation, in a later release of this crate. Until then each
//! suite only proves that the implementation can be driven through its trait object.

use crate::{DateQueries, MetaQueries};

// Unused until the recorded cases arrive with the implementation (Task 3).
#[allow(dead_code)]
fn ensure(check: &str, ok: bool, detail: impl FnOnce() -> String) {
    assert!(ok, "query check `{check}` failed: {}", detail());
}

/// Runs every `WP_Meta_Query` check against `q`, panicking naming the failing check.
///
/// Holds no cases yet: they arrive with the implementation.
pub fn meta_queries_suite(q: &dyn MetaQueries) {
    let _ = q;
}

/// Runs every `WP_Date_Query` check against `q`, panicking naming the failing check.
///
/// Holds no cases yet: they arrive with the implementation.
pub fn date_queries_suite(q: &dyn DateQueries) {
    let _ = q;
}
