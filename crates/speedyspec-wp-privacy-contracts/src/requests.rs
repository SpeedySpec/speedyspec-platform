//! Personal data requests (wp-admin/includes/privacy-tools.php).

use std::fmt;

/// A `user_request` post's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(pub u64);

/// The two kinds of request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestType {
    /// `export_personal_data`.
    Export,
    /// `remove_personal_data`.
    Erase,
}

impl RequestType {
    /// The request type an action name names, or `None`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "export_personal_data" => Some(Self::Export),
            "remove_personal_data" => Some(Self::Erase),
            _ => None,
        }
    }

    /// The action name.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Export => "export_personal_data",
            Self::Erase => "remove_personal_data",
        }
    }
}

/// A request as `wp_get_user_request()` answers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserRequest {
    pub id: RequestId,
    pub user_id: u64,
    pub email: String,
    pub action_name: String,
    pub status: String,
    /// Unix time it was created.
    pub created: i64,
    pub modified: i64,
    /// Unix time it was confirmed, `0` when not.
    pub confirmed: i64,
    /// Unix time it was completed, `0` when not.
    pub completed: i64,
}

/// A `WP_Error`'s first code and message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivacyError {
    pub code: String,
    pub message: String,
}

/// A failure the privacy ports cannot hide (the database, a hook callback).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortError(pub String);

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PortError {}

/// Personal data requests. Deleting one stays `PostWrites::delete( id, true )` (posts contracts), as the reference
/// calls `wp_delete_post()`.
pub trait UserRequests {
    /// `_wp_privacy_action_request_types()`.
    fn action_types(&self) -> Vec<String>;

    /// `wp_create_user_request( $email, $action, [], $status )`; `Ok(None)` for a falsy id.
    fn create(
        &self,
        email: &str,
        action: &str,
        status: &str,
    ) -> Result<Result<Option<RequestId>, PrivacyError>, PortError>;

    /// `wp_send_user_request()`.
    fn send(&self, id: RequestId) -> Result<Result<(), PrivacyError>, PortError>;

    /// `_wp_privacy_resend_request()`.
    fn resend(&self, id: RequestId) -> Result<Result<(), PrivacyError>, PortError>;

    /// `_wp_privacy_completed_request()`.
    fn complete(&self, id: RequestId) -> Result<Result<(), PrivacyError>, PortError>;

    /// `wp_get_user_request()`.
    fn get(&self, id: RequestId) -> Result<Option<UserRequest>, PortError>;

    /// `_wp_personal_data_cleanup_requests()`.
    fn cleanup(&self) -> Result<(), PortError>;
}
