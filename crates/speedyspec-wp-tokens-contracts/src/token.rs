//! A token, its one-time secret and what verification yields.

use std::fmt;

use speedyspec_wp_users_contracts::UserId;
use zeroize::Zeroizing;

use crate::scope::TokenScope;

/// The prefix every token secret starts with, followed by 43 base64url characters (32 random bytes).
pub const TOKEN_PREFIX: &str = "sst_";

/// A token's public id (uuid text). Not secret.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct TokenId(String);

impl TokenId {
    /// Wraps the id text.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The id text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A token's secret, shown once at issue. Zeroized on drop; `Debug` never prints it; not `Clone`, not `Serialize`.
pub struct TokenSecret(Zeroizing<String>);

impl TokenSecret {
    /// Wraps the secret text.
    pub fn new(secret: String) -> Self {
        Self(Zeroizing::new(secret))
    }

    /// The secret text. Hand it only to the caller who is being shown it once.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for TokenSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenSecret(***)")
    }
}

/// A stored token's metadata. The secret itself is never kept; only its hash is. (`UserId` has no serde support, so
/// this type has none either.)
#[derive(Debug, Clone, PartialEq)]
pub struct ApiToken {
    /// The public id.
    pub id: TokenId,
    /// The local user the token acts as.
    pub user: UserId,
    /// A human label.
    pub name: String,
    /// What the token may call.
    pub scopes: Vec<TokenScope>,
    /// Created, Unix seconds.
    pub created: i64,
    /// Expiry, Unix seconds; `None` never expires.
    pub expires: Option<i64>,
    /// Last verified, Unix seconds.
    pub last_used: Option<i64>,
}

/// A freshly issued token: its secret (shown once) and its metadata.
pub struct IssuedToken {
    /// The secret.
    pub secret: TokenSecret,
    /// The metadata.
    pub token: ApiToken,
}

impl fmt::Debug for IssuedToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IssuedToken")
            .field("secret", &format_args!("***"))
            .field("token", &self.token)
            .finish()
    }
}

/// What a successful verification proves.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedToken {
    /// The token's id.
    pub id: TokenId,
    /// The local user it acts as.
    pub user: UserId,
    /// What it may call.
    pub scopes: Vec<TokenScope>,
}
