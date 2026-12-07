//! `WP_Application_Passwords` and wp-admin/includes/user.php's authorize check.

use crate::{Redacted, UserError, UserId, UserWriteError};

/// One stored application password (`get_user_application_passwords()`), without its hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationPassword {
    pub uuid: String,
    pub app_id: String,
    pub name: String,
    /// Unix time it was created.
    pub created: i64,
    /// Unix time it was last used, if ever.
    pub last_used: Option<i64>,
    /// The address it was last used from, if ever.
    pub last_ip: Option<String>,
}

/// A password just created: the plain password (shown once) and its stored item. `Debug` redacts the password.
#[derive(Clone, PartialEq, Eq)]
pub struct NewApplicationPassword {
    pub password: Redacted,
    pub item: ApplicationPassword,
}

impl std::fmt::Debug for NewApplicationPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewApplicationPassword")
            .field("password", &self.password)
            .field("item", &self.item)
            .finish()
    }
}

/// An `authorize-application.php` request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorizeRequest {
    pub app_name: String,
    pub app_id: String,
    pub success_url: String,
    pub reject_url: String,
}

/// A user's application passwords.
pub trait ApplicationPasswords {
    /// `wp_is_application_passwords_available()`.
    fn available(&self) -> Result<bool, UserError>;

    /// `wp_is_application_passwords_available_for_user()`.
    fn available_for_user(&self, user: UserId) -> Result<bool, UserError>;

    /// `WP_Application_Passwords::get_user_application_passwords()`, in stored order.
    fn list(&self, user: UserId) -> Result<Vec<ApplicationPassword>, UserError>;

    /// `WP_Application_Passwords::create_new_application_password( $user_id, wp_slash( [ name, app_id ] ) )`; the
    /// inner `Err` is the `WP_Error`.
    fn create(
        &self,
        user: UserId,
        name: &str,
        app_id: &str,
    ) -> Result<Result<NewApplicationPassword, UserWriteError>, UserError>;

    /// `WP_Application_Passwords::chunk_password()`: the password in groups of four, still the secret, so it stays
    /// [`Redacted`] (its `Debug` shows no plaintext) until the one place it goes into a response body.
    fn chunk(&self, password: &Redacted) -> Redacted;

    /// `wp_is_authorize_application_password_request_valid()`: every error in order (its action fires inside).
    fn validate_authorize(
        &self,
        request: &AuthorizeRequest,
        user: UserId,
    ) -> Result<Vec<UserWriteError>, UserError>;
}
