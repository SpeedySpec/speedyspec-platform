//! The Secrets API's Rust surface: read a secret, or create it once.

use zeroize::Zeroizing;

use crate::{Scope, Secret, SecretName, SecretsError};

/// Reads secrets and creates them on first use, from Rust.
///
/// This is the Application Service over [`SecretStorage`](crate::SecretStorage), [`Keyring`](crate::Keyring) and
/// [`Cipher`](crate::Cipher): callers hand it a [`Scope`] and a [`SecretName`] and get plaintext back, never a
/// sealed record. It is a SpeedySpec surface with no counterpart in the
/// [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
/// ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)), which names no create-if-absent call.
///
/// Reads are not gated by capabilities, so code with no user (cron, anonymous requests) can read its secrets.
pub trait SecretsStore {
    /// The CURRENT version of the secret, or `None` when no secret has that name in that scope.
    ///
    /// Fails with [`SecretsError::Unavailable`] and its kin when the backend cannot answer; it never answers `None`
    /// for a backend it could not reach.
    fn get(&self, scope: &Scope, name: &SecretName) -> Result<Option<Secret>, SecretsError>;

    /// The stored CURRENT version when one exists. Otherwise it seals what `generate` returns and stores it only
    /// if the name is still absent (`store_if` with `expected = None`); when another writer's record got there
    /// first ([`SecretsError::Conflict`]), it answers the record that won, and the value it generated is dropped.
    ///
    /// Replicas behind a load balancer converge on one value without coordinating: they race on the compare-and-swap
    /// and all answer the winner. `generate` is not called when a secret is already stored.
    ///
    /// A failure never falls back. When `generate` fails, or the backend is unavailable, the error is returned
    /// and nothing is stored; the caller does not get a stand-in value.
    fn get_or_create(
        &self,
        scope: &Scope,
        name: &SecretName,
        generate: &dyn Fn() -> Result<Zeroizing<Vec<u8>>, SecretsError>,
    ) -> Result<Secret, SecretsError>;
}
