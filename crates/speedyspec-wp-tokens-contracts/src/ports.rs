//! The port the admin and the hub call.

use speedyspec_wp_users_contracts::UserId;

use crate::error::{TokenError, TokenRejected};
use crate::scope::TokenScope;
use crate::token::{ApiToken, IssuedToken, TokenId, VerifiedToken};

/// Fine-grained API tokens: issue, verify, revoke, list. Implementations hold only a hash of each secret.
pub trait ApiTokens {
    /// Issues a token for `user`; the secret in the result is the only time it is shown.
    fn issue(
        &self,
        user: UserId,
        name: &str,
        scopes: &[TokenScope],
        expires: Option<i64>,
    ) -> Result<IssuedToken, TokenError>;

    /// Checks a presented secret.
    fn verify(&self, secret: &str) -> Result<VerifiedToken, TokenRejected>;

    /// Revokes a token; `false` if there was no such live token.
    fn revoke(&self, id: &TokenId) -> Result<bool, TokenError>;

    /// A user's tokens (metadata only).
    fn list(&self, user: UserId) -> Result<Vec<ApiToken>, TokenError>;
}
