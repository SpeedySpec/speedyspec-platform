//! A `WP_Error` entry as a plain value.

/// One `WP_Error` entry a multisite function answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteError {
    pub code: String,
    pub message: String,
    /// The form field the error belongs to (`user_name`, `user_email`), when it names one.
    pub field: Option<String>,
}
