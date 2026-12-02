//! What the users API reports: the failures it cannot hide.

use std::fmt;

/// A failure a users operation cannot hide. Where WordPress answers a `WP_Error`, an operation answers it as a
/// value instead (later releases add those values).
#[derive(Debug)]
#[non_exhaustive]
pub enum UserError {
    /// A hook callback failed (`map_meta_cap`, the `auth_*` meta filters, `wp_roles_init`, `role_has_cap`, the
    /// super-admin actions and the rest).
    Hook(String),
    /// The database reported a failure.
    Database(String),
    /// The options API failed (the `{$prefix}user_roles` option, `site_admins`, `default_role`).
    Options(String),
    /// The object cache failed.
    Cache(String),
    /// The Secrets API failed (salts and auth keys, in a later release).
    Secrets(String),
    /// A PHP `TypeError` WordPress's own code raises, with PHP's message.
    Type(String),
    /// A PHP throwable other than a `TypeError` that WordPress's own code raises, with its class and message.
    Thrown {
        /// The throwable's class.
        class: String,
        /// Its message.
        message: String,
    },
}

impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UserError::Hook(e) => write!(f, "a hook failed: {e}"),
            UserError::Database(e) => write!(f, "the database failed: {e}"),
            UserError::Options(e) => write!(f, "the options API failed: {e}"),
            UserError::Cache(e) => write!(f, "the object cache failed: {e}"),
            UserError::Secrets(e) => write!(f, "the Secrets API failed: {e}"),
            UserError::Type(e) => f.write_str(e),
            UserError::Thrown { class, message } => write!(f, "{class}: {message}"),
        }
    }
}

impl std::error::Error for UserError {}
