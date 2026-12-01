//! What storage holds: sealed values and their wrapped data keys, never plaintext.

use crate::SecretsError;

/// The [`SealedRecord`] encoding this crate writes and reads.
pub const RECORD_FORMAT: u8 = 1;

/// A data key wrapped (encrypted) by a keyring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedKey {
    /// The [`Keyring::id`](crate::Keyring::id) that wrapped it.
    pub keyring: String,
    /// Which of that keyring's master keys wrapped it (for the local keyring, the first 8 bytes of a hash of the
    /// master key, in hex).
    pub key_id: String,
    /// The wrapped bytes.
    pub bytes: Vec<u8>,
}

/// One sealed version of a secret: the ciphertext, the data key that opens it (wrapped), and the fingerprint
/// computed when it was written. A SpeedySpec type: the
/// [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
/// ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)) leaves the at-rest form to its storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedSecret {
    /// The sealing format (cipher and associated-data layout), bound into the associated data.
    pub format: u8,
    pub wrapped: WrappedKey,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
    /// Unix seconds.
    pub created_at: i64,
    /// Stored when written, never recomputed: a master-key rotation leaves it alone.
    pub fingerprint: String,
}

/// A secret as storage holds it: CURRENT and, after a second set, PREVIOUS. The aggregate
/// [`SecretStorage`](crate::SecretStorage) stores and loads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedRecord {
    pub current: SealedSecret,
    pub previous: Option<SealedSecret>,
}

impl SealedRecord {
    /// The versioned, fixed-layout encoding: the format byte [`RECORD_FORMAT`], CURRENT, then a byte `0` or `1`
    /// and PREVIOUS when it is `1`. A sealed secret is its format byte, the keyring id, key id, wrapped key, nonce
    /// and ciphertext (each a big-endian `u32` length and the bytes), `created_at` (big-endian `i64`) and the
    /// fingerprint (length-prefixed).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = vec![RECORD_FORMAT];
        put_secret(&mut out, &self.current);
        match &self.previous {
            None => out.push(0),
            Some(previous) => {
                out.push(1);
                put_secret(&mut out, previous);
            }
        }
        out
    }

    /// Reads [`SealedRecord::to_bytes`]'s encoding. An unknown format, a truncated record or trailing bytes are
    /// [`SecretsError::Invalid`].
    pub fn from_bytes(bytes: &[u8]) -> Result<SealedRecord, SecretsError> {
        let mut r = Reader(bytes);
        let format = r.u8()?;
        if format != RECORD_FORMAT {
            return Err(SecretsError::Invalid(format!(
                "unknown sealed record format {format}"
            )));
        }
        let current = r.secret()?;
        let previous = match r.u8()? {
            0 => None,
            1 => Some(r.secret()?),
            _ => return Err(invalid("a bad PREVIOUS marker")),
        };
        if !r.0.is_empty() {
            return Err(invalid("trailing bytes"));
        }
        Ok(SealedRecord { current, previous })
    }
}

fn invalid(what: &str) -> SecretsError {
    SecretsError::Invalid(format!("a sealed record has {what}"))
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).expect("a sealed field is under 4 GiB");
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(bytes);
}

fn put_secret(out: &mut Vec<u8>, s: &SealedSecret) {
    out.push(s.format);
    put_bytes(out, s.wrapped.keyring.as_bytes());
    put_bytes(out, s.wrapped.key_id.as_bytes());
    put_bytes(out, &s.wrapped.bytes);
    put_bytes(out, &s.nonce);
    put_bytes(out, &s.ciphertext);
    out.extend_from_slice(&s.created_at.to_be_bytes());
    put_bytes(out, s.fingerprint.as_bytes());
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], SecretsError> {
        if self.0.len() < n {
            return Err(invalid("been truncated"));
        }
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Ok(head)
    }

    fn u8(&mut self) -> Result<u8, SecretsError> {
        Ok(self.take(1)?[0])
    }

    fn bytes(&mut self) -> Result<Vec<u8>, SecretsError> {
        let len = u32::from_be_bytes(self.take(4)?.try_into().expect("4 bytes"));
        let len = usize::try_from(len).map_err(|_| invalid("a field too long"))?;
        Ok(self.take(len)?.to_vec())
    }

    fn string(&mut self) -> Result<String, SecretsError> {
        String::from_utf8(self.bytes()?).map_err(|_| invalid("a text field that is not UTF-8"))
    }

    fn secret(&mut self) -> Result<SealedSecret, SecretsError> {
        let format = self.u8()?;
        let keyring = self.string()?;
        let key_id = self.string()?;
        let bytes = self.bytes()?;
        let nonce = self.bytes()?;
        let ciphertext = self.bytes()?;
        let created_at = i64::from_be_bytes(self.take(8)?.try_into().expect("8 bytes"));
        let fingerprint = self.string()?;
        Ok(SealedSecret {
            format,
            wrapped: WrappedKey {
                keyring,
                key_id,
                bytes,
            },
            nonce,
            ciphertext,
            created_at,
            fingerprint,
        })
    }
}
