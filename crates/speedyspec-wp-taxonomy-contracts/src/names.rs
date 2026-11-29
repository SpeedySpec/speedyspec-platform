//! A taxonomy's name, as PHP holds it.

use std::fmt;

use speedyspec_php_serialize::PhpKey;
use speedyspec_php_serialize::semantics::is_integer_key;

/// A taxonomy's name: bytes, as PHP's strings are.
///
/// `register_taxonomy()` checks a name's length but not its characters (taxonomy.php L537), so a name need not be
/// UTF-8. This type does no checking; the registry rules do.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaxonomyName(Vec<u8>);

impl TaxonomyName {
    /// A name, as given.
    pub fn new(name: impl Into<Vec<u8>>) -> Self {
        Self(name.into())
    }

    /// The name's bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The key `$wp_taxonomies[ $taxonomy ]` stores it under. PHP turns a canonical decimal string (`"123"`) into
    /// the int `123`; `"0123"`, `"-0"` and `"1e3"` stay strings.
    pub fn key(&self) -> PhpKey {
        if is_integer_key(&self.0)
            && let Some(i) = std::str::from_utf8(&self.0)
                .ok()
                .and_then(|s| s.parse::<i64>().ok())
        {
            return PhpKey::Int(i);
        }
        PhpKey::Str(self.0.clone())
    }

    /// The name of a key `$wp_taxonomies` holds: an int key in decimal.
    pub fn from_key(key: &PhpKey) -> Self {
        match key {
            PhpKey::Int(i) => Self(i.to_string().into_bytes()),
            PhpKey::Str(s) => Self(s.clone()),
        }
    }
}

impl From<&str> for TaxonomyName {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl fmt::Display for TaxonomyName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.0))
    }
}
