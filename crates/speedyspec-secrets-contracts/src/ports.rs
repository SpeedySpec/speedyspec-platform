//! The outbound ports the Secrets API's Service Layer calls: where sealed records live, who wraps data keys, the
//! cipher that seals values, and the key derivation the local keyring uses.
//!
//! The [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
//! ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)) replaces its storage with a `secrets.php`
//! drop-in. SpeedySpec splits storage and keyring into separate ports, each bound in the container and rebindable
//! from PHP through a `#[php_port]` twin.

use zeroize::Zeroizing;

use crate::{DataKey, Scope, SealedRecord, SecretName, SecretsError, WrappedKey};

/// The Repository for the [`SealedRecord`] aggregate. It only ever sees sealed records, never plaintext.
pub trait SecretStorage {
    /// The record, or `None` when no secret has that name in that scope.
    fn load(&self, scope: &Scope, name: &SecretName) -> Result<Option<SealedRecord>, SecretsError>;
    /// Stores the record unconditionally, replacing any record of that name in that scope.
    fn store(
        &self,
        scope: &Scope,
        name: &SecretName,
        record: &SealedRecord,
    ) -> Result<(), SecretsError>;
    /// Compare-and-swap: stores `record` only when the stored record equals `expected`, where `None` means no
    /// record may exist yet. Any other stored state is [`SecretsError::Conflict`], and nothing is written. Replicas
    /// writing the same secret never coordinate; the loser of a race sees `Conflict`.
    fn store_if(
        &self,
        scope: &Scope,
        name: &SecretName,
        expected: Option<&SealedRecord>,
        record: &SealedRecord,
    ) -> Result<(), SecretsError>;
    /// Removes the record; `false` when there was none.
    fn delete(&self, scope: &Scope, name: &SecretName) -> Result<bool, SecretsError>;
    /// Every name stored in that scope.
    fn names(&self, scope: &Scope) -> Result<Vec<SecretName>, SecretsError>;
}

/// Wraps and unwraps data keys under a master key it holds (locally, or in Vault Transit).
///
/// Its master key is dedicated to secrets: unlike the proposal's fallback, it is never derived from salts,
/// `wp-config.php` constants or auth keys.
///
/// [`Keyring::unwrap`] and [`Keyring::rewrap`] refuse a wrapped key the same way:
///
/// | The wrapped key | Error |
/// |---|---|
/// | names another keyring in [`WrappedKey::keyring`] | [`SecretsError::KeyMismatch`] |
/// | names a [`WrappedKey::key_id`] this keyring does not hold (neither current nor previous) | [`SecretsError::KeyMismatch`] |
/// | was wrapped for another scope | [`SecretsError::Tampered`] |
/// | has had its bytes changed | [`SecretsError::Tampered`] |
pub trait Keyring {
    /// Names this keyring in [`WrappedKey::keyring`].
    fn id(&self) -> &str;
    /// Wraps `key` for `scope`. Two wraps of the same key differ, and a key wrapped for one scope never unwraps
    /// under another.
    fn wrap(&self, scope: &Scope, key: &DataKey) -> Result<WrappedKey, SecretsError>;
    /// Unwraps a key [`Keyring::wrap`] gave; refusals as the table above.
    fn unwrap(&self, scope: &Scope, wrapped: &WrappedKey) -> Result<DataKey, SecretsError>;
    /// Re-wraps under the current master key, for master-key rotation, without exposing the value it seals;
    /// refusals as the table above.
    fn rewrap(&self, scope: &Scope, wrapped: &WrappedKey) -> Result<WrappedKey, SecretsError>;
    /// A keyed hash of `value`, as 16 lowercase hex characters. The same value in the same scope gives the same
    /// fingerprint.
    fn fingerprint(&self, scope: &Scope, value: &[u8]) -> Result<String, SecretsError>;
}

/// The authenticated cipher: XChaCha20-Poly1305 IETF over libsodium, in the server.
pub trait Cipher {
    /// A fresh random key.
    fn random_key(&self) -> DataKey;
    /// Seals `plaintext` under `key`, binding `aad`. Returns the nonce and the ciphertext.
    fn seal(&self, key: &DataKey, aad: &[u8], plaintext: &[u8]) -> (Vec<u8>, Vec<u8>);
    /// Opens what [`Cipher::seal`] gave, into memory zeroized on drop; [`SecretsError::Tampered`] when
    /// authentication fails.
    fn open(
        &self,
        key: &DataKey,
        aad: &[u8],
        nonce: &[u8],
        ciphertext: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, SecretsError>;
}

/// Subkeys and keyed hashes over a master key, which the local keyring uses for per-scope keys and fingerprints.
pub trait KeyDerivation {
    /// Derives subkey `subkey_id` of `master` in `context` (libsodium's `crypto_kdf_derive_from_key`).
    fn derive(&self, master: &DataKey, subkey_id: u64, context: [u8; 8]) -> DataKey;
    /// A keyed hash (BLAKE2b-256) of `value`.
    fn keyed_hash(&self, key: &DataKey, value: &[u8]) -> [u8; 32];
}
