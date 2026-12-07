//! `retrieve_password()`.

use crate::{UserError, UserWriteError};

/// Sending a password reset.
pub trait PasswordReset {
    /// `retrieve_password( $login )`: `Ok(Ok(()))` for true, or WordPress's `WP_Error` (its first code and message;
    /// `retrieve_password_email_failure` when the mail fails).
    fn retrieve_password(&self, login: &str) -> Result<Result<(), UserWriteError>, UserError>;
}
