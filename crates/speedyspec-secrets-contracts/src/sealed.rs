//! What storage holds: sealed values and their wrapped data keys, never plaintext.

use crate::SecretsError;

/// The [`SealedRecord`] encoding this crate writes and reads.
pub const RECORD_FORMAT: u8 = 1;

/// A data key wrapped (encrypted) by a keyring.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WrappedKey {
    keyring: String,
    key_id: String,
    bytes: Vec<u8>,
}

impl WrappedKey {
    /// `keyring` is the [`Keyring::id`](crate::Keyring::id) that wrapped it; `key_id` names which of that keyring's
    /// master keys did (for the local keyring, the first 8 bytes of a hash of the master key, in hex).
    pub fn new(
        keyring: impl Into<String>,
        key_id: impl Into<String>,
        bytes: Vec<u8>,
    ) -> WrappedKey {
        WrappedKey {
            keyring: keyring.into(),
            key_id: key_id.into(),
            bytes,
        }
    }

    pub fn keyring(&self) -> &str {
        &self.keyring
    }

    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// The wrapped bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// One sealed version of a secret: the ciphertext, the data key that opens it (wrapped), and the fingerprint
/// computed when it was written. A SpeedySpec type: the
/// [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
/// ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)) leaves the at-rest form to its storage.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SealedSecret {
    format: u8,
    wrapped: WrappedKey,
    nonce: Vec<u8>,
    ciphertext: Vec<u8>,
    created_at: i64,
    fingerprint: String,
}

impl SealedSecret {
    /// `format` is the sealing format (cipher and associated-data layout), bound into the associated data;
    /// `created_at` is Unix seconds; `fingerprint` is computed when written and never recomputed.
    pub fn new(
        format: u8,
        wrapped: WrappedKey,
        nonce: Vec<u8>,
        ciphertext: Vec<u8>,
        created_at: i64,
        fingerprint: impl Into<String>,
    ) -> SealedSecret {
        SealedSecret {
            format,
            wrapped,
            nonce,
            ciphertext,
            created_at,
            fingerprint: fingerprint.into(),
        }
    }

    /// The same sealed value with its data key wrapped anew, as master-key rotation leaves it: the ciphertext,
    /// nonce, time and fingerprint are kept.
    pub fn with_wrapped(self, wrapped: WrappedKey) -> SealedSecret {
        SealedSecret { wrapped, ..self }
    }

    pub fn format(&self) -> u8 {
        self.format
    }

    pub fn wrapped(&self) -> &WrappedKey {
        &self.wrapped
    }

    pub fn nonce(&self) -> &[u8] {
        &self.nonce
    }

    pub fn ciphertext(&self) -> &[u8] {
        &self.ciphertext
    }

    /// Unix seconds.
    pub fn created_at(&self) -> i64 {
        self.created_at
    }

    /// Stored when written, never recomputed: a master-key rotation leaves it alone.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
}

/// A secret as storage holds it: CURRENT and, after a second set, PREVIOUS. The aggregate
/// [`SecretStorage`](crate::SecretStorage) stores and loads.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SealedRecord {
    current: SealedSecret,
    previous: Option<SealedSecret>,
}

impl SealedRecord {
    pub fn new(current: SealedSecret, previous: Option<SealedSecret>) -> SealedRecord {
        SealedRecord { current, previous }
    }

    pub fn current(&self) -> &SealedSecret {
        &self.current
    }

    pub fn previous(&self) -> Option<&SealedSecret> {
        self.previous.as_ref()
    }

    /// CURRENT and PREVIOUS, by value: a set moves CURRENT to PREVIOUS.
    pub fn into_parts(self) -> (SealedSecret, Option<SealedSecret>) {
        (self.current, self.previous)
    }
}

impl SealedRecord {
    /// The versioned, fixed-layout encoding: the format byte [`RECORD_FORMAT`], CURRENT, then a byte `0` or `1`
    /// and PREVIOUS when it is `1`. A sealed secret is its format byte, the keyring id, key id, wrapped key, nonce
    /// and ciphertext (each a big-endian `u32` length and the bytes), `created_at` (big-endian `i64`) and the
    /// fingerprint (length-prefixed). [`SecretsError::Invalid`] when a field is 4 GiB or more.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SecretsError> {
        let mut out = vec![RECORD_FORMAT];
        put_secret(&mut out, &self.current)?;
        match &self.previous {
            None => out.push(0),
            Some(previous) => {
                out.push(1);
                put_secret(&mut out, previous)?;
            }
        }
        Ok(out)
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

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), SecretsError> {
    let len = u32::try_from(bytes.len()).map_err(|_| invalid("a field of 4 GiB or more"))?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

fn put_secret(out: &mut Vec<u8>, s: &SealedSecret) -> Result<(), SecretsError> {
    out.push(s.format);
    put_bytes(out, s.wrapped.keyring.as_bytes())?;
    put_bytes(out, s.wrapped.key_id.as_bytes())?;
    put_bytes(out, &s.wrapped.bytes)?;
    put_bytes(out, &s.nonce)?;
    put_bytes(out, &s.ciphertext)?;
    out.extend_from_slice(&s.created_at.to_be_bytes());
    put_bytes(out, s.fingerprint.as_bytes())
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
        let len = u32::from_be_bytes(
            self.take(4)?
                .try_into()
                .map_err(|_| invalid("a bad length"))?,
        );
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
        let created_at = i64::from_be_bytes(
            self.take(8)?
                .try_into()
                .map_err(|_| invalid("a bad creation time"))?,
        );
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
