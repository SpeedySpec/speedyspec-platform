//! `WP_Session_Tokens`, as the admin's people screens use it.

use crate::{UserError, UserId};

/// A user's login sessions.
pub trait UserSessions {
    /// `WP_Session_Tokens::destroy_others( $token )`: keeps the session whose verifier is `keep` (the sha256 of the
    /// raw token).
    fn destroy_others(&self, user: UserId, keep: &str) -> Result<(), UserError>;

    /// `WP_Session_Tokens::destroy_all()`.
    fn destroy_all(&self, user: UserId) -> Result<(), UserError>;
}
