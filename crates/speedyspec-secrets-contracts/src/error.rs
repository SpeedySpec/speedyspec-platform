//! What the Secrets API reports when it cannot store, load or open a secret.
//!
//! Mirrors the failures the [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
//! ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)) returns as `WP_Error`. SpeedySpec adds
//! [`SecretsError::KeyMismatch`], so a record sealed under a retired master key never reads as tampering.

use std::fmt;

use speedyspec_wp_hooks_contracts::HookError;

/// A failure of the Secrets API or one of its ports.
///
/// No variant ever carries a secret's plaintext, a data key or a master key. The strings name what failed (a
/// backend, a field, a rule), never a value.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum SecretsError {
    /// No secret has that name in that scope.
    NotFound,
    /// The backend (a database, Vault) cannot be reached or refused to authenticate. Never falls back.
    Unavailable(String),
    /// Authentication failed: the sealed record or wrapped key was changed, or moved to another name or scope.
    Tampered,
    /// The record was sealed under a master key this keyring does not hold (neither current nor previous).
    KeyMismatch,
    /// The caller may not do this.
    Denied,
    /// A compare-and-swap write found another record than the one it expected (a concurrent writer won).
    Conflict,
    /// A bad name, value or encoding; the message names the rule, never the value.
    Invalid(String),
    /// The storage failed (a database or KV write).
    Storage(String),
    /// A hook callback failed; its payload (a PHP exception) is kept whole, to be rethrown.
    Hook(HookError),
}

impl fmt::Display for SecretsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecretsError::NotFound => f.write_str("no secret has that name"),
            SecretsError::Unavailable(e) => write!(f, "the secrets backend is unavailable: {e}"),
            SecretsError::Tampered => f.write_str("the sealed secret failed authentication"),
            SecretsError::KeyMismatch => {
                f.write_str("the secret was sealed under a master key this keyring does not hold")
            }
            SecretsError::Denied => f.write_str("not allowed to manage secrets"),
            SecretsError::Conflict => {
                f.write_str("the secret changed since it was read; another writer won")
            }
            SecretsError::Invalid(e) => write!(f, "invalid secret: {e}"),
            SecretsError::Storage(e) => write!(f, "the secret storage failed: {e}"),
            SecretsError::Hook(e) => write!(f, "a hook failed: {e}"),
        }
    }
}

impl std::error::Error for SecretsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SecretsError::Hook(e) => Some(e),
            _ => None,
        }
    }
}

impl From<HookError> for SecretsError {
    fn from(e: HookError) -> SecretsError {
        SecretsError::Hook(e)
    }
}
