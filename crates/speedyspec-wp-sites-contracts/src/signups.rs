//! Network user signups (ms-functions.php).

use speedyspec_wp_users_contracts::{UserError, UserId};

use crate::SiteError;

/// What `wpmu_validate_user_signup()` answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignupCheck {
    /// The login, as sanitized.
    pub login: String,
    /// The email, as sanitized.
    pub email: String,
    /// Every error, in order.
    pub errors: Vec<SiteError>,
}

/// Signing users up and activating them.
pub trait Signups {
    /// `wpmu_validate_user_signup()`.
    fn validate_user(&self, login: &str, email: &str) -> Result<SignupCheck, UserError>;

    /// `wpmu_signup_user()`, with the site and role the user is to be added with.
    fn signup_user(
        &self,
        login: &str,
        email: &str,
        add_to_blog: u64,
        new_role: &str,
    ) -> Result<(), UserError>;

    /// The `signups` row's activation key.
    fn activation_key(&self, login: &str, email: &str) -> Result<Option<String>, UserError>;

    /// `wpmu_activate_signup()`: the new user's id, or its `WP_Error`.
    fn activate(&self, key: &str) -> Result<Result<UserId, SiteError>, UserError>;
}
