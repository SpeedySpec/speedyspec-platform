//! The plaintext, held so it never leaks, and the data keys that seal it.

use std::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::SecretsError;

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
    /// The plaintext, with the fingerprint stored beside it when it was sealed (16 hex characters, from the
    /// keyring at write time). A secret always carries its fingerprint.
    pub fn new(value: Zeroizing<Vec<u8>>, fingerprint: String) -> Secret {
        Secret { value, fingerprint }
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
///
/// It lives in one heap box that is zeroized on drop, and never hands out a copy: [`DataKey::as_bytes`] lends the
/// bytes, and there is no `Clone` or `Copy`. `Debug` never shows them. A SpeedySpec type with no counterpart in the
/// proposal.
pub struct DataKey(Box<[u8; DATA_KEY_LEN]>);

impl DataKey {
    /// Moves `bytes` into the key's box; the argument is zeroized when it drops.
    pub fn from_bytes(bytes: Zeroizing<[u8; DATA_KEY_LEN]>) -> DataKey {
        let mut key = Box::new([0u8; DATA_KEY_LEN]);
        key.copy_from_slice(bytes.as_ref());
        DataKey(key)
    }

    /// Copies `bytes` into the key's box. [`SecretsError::Invalid`] unless it is exactly [`DATA_KEY_LEN`] bytes.
    pub fn from_slice(bytes: &[u8]) -> Result<DataKey, SecretsError> {
        if bytes.len() != DATA_KEY_LEN {
            return Err(SecretsError::Invalid(format!(
                "a key is {DATA_KEY_LEN} bytes"
            )));
        }
        let mut key = Box::new([0u8; DATA_KEY_LEN]);
        key.copy_from_slice(bytes);
        Ok(DataKey(key))
    }

    pub fn as_bytes(&self) -> &[u8; DATA_KEY_LEN] {
        &self.0
    }
}

impl Drop for DataKey {
    fn drop(&mut self) {
        self.0.as_mut().zeroize();
    }
}

impl ZeroizeOnDrop for DataKey {}

impl fmt::Debug for DataKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataKey(..)")
    }
}
