//! The plaintext, held so it never leaks, and the data keys that seal it.

use std::fmt;

use zeroize::{Zeroize, Zeroizing};

/// Which of a secret's two versions to read: the one set last, or the one it replaced.
///
/// Follows the [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
/// ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)): CURRENT and PREVIOUS, for rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecretVersion {
    Current,
    Previous,
}

/// A secret's plaintext.
///
/// Mirrors the proposal's `WP_Secret`
/// ([proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/),
/// [Trac #66187](https://core.trac.wordpress.org/ticket/66187)): the value comes out only through
/// [`Secret::reveal`], and `Debug` shows only the fingerprint. It differs in that the bytes are zeroized on drop,
/// and that it has no `Display`, `Clone` or `Serialize` at all, so it cannot be copied or printed by accident.
pub struct Secret {
    value: Zeroizing<Vec<u8>>,
    fingerprint: String,
}

impl Secret {
    /// Takes ownership of the plaintext. The fingerprint is empty until [`Secret::with_fingerprint`] sets it.
    pub fn from_bytes(value: Vec<u8>) -> Secret {
        Secret {
            value: Zeroizing::new(value),
            fingerprint: String::new(),
        }
    }

    /// Sets the fingerprint stored with the sealed value (16 hex characters, from the keyring at write time).
    pub fn with_fingerprint(mut self, fingerprint: impl Into<String>) -> Secret {
        self.fingerprint = fingerprint.into();
        self
    }

    /// The plaintext.
    pub fn reveal(&self) -> &[u8] {
        &self.value
    }

    /// The fingerprint: a keyed hash of the value, safe to log or compare.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Secret(fp={})", self.fingerprint)
    }
}

/// The length of a [`DataKey`], in bytes.
pub const DATA_KEY_LEN: usize = 32;

/// A 32-byte symmetric key: a data key that seals one value, a master key, or a subkey derived from one.
/// Zeroized on drop; `Debug` never shows the bytes. A SpeedySpec type with no counterpart in the proposal.
pub struct DataKey([u8; DATA_KEY_LEN]);

impl DataKey {
    pub fn from_bytes(bytes: [u8; DATA_KEY_LEN]) -> DataKey {
        DataKey(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; DATA_KEY_LEN] {
        &self.0
    }
}

impl Drop for DataKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl fmt::Debug for DataKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataKey(..)")
    }
}
