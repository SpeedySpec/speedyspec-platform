//! A secret's validated name.

use std::fmt;

use crate::SecretsError;

/// The longest name, in bytes: with the `_speedyspec_network_secret_` prefix it still fits a 191-byte option name.
pub const MAX_NAME_LEN: usize = 150;

/// A secret's name: `[a-z0-9_.-]`, 1 to [`MAX_NAME_LEN`] bytes.
///
/// The [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
/// ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)) names secrets with plain strings. SpeedySpec
/// validates them once, here, so every adapter can use a name as a key or path segment as it is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SecretName(String);

impl SecretName {
    /// Validates `name`. A refused name is never echoed in the error, since it may be a mistyped value.
    pub fn new(name: &str) -> Result<SecretName, SecretsError> {
        if name.is_empty() || name.len() > MAX_NAME_LEN {
            return Err(SecretsError::Invalid(format!(
                "a secret name is 1 to {MAX_NAME_LEN} bytes"
            )));
        }
        if !name
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-'))
        {
            return Err(SecretsError::Invalid(
                "a secret name uses only a-z, 0-9, '_', '.' and '-'".to_owned(),
            ));
        }
        Ok(SecretName(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SecretName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
