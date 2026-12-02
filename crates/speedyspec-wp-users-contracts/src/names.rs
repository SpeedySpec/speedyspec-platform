//! The ids and names the users API speaks in.

use std::fmt;

use speedyspec_php_serialize::PhpKey;
use speedyspec_php_serialize::semantics::is_integer_key;

/// A user's id, `wp_users.ID`. WordPress treats `0` as nobody.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UserId(pub i64);

/// A site's id, `wp_blogs.blog_id`; `1` on a single site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SiteId(pub u64);

/// A role's name, the key `$wp_roles->roles` holds it under: bytes, as PHP's strings are.
///
/// `add_role()` checks only that the name isn't `empty()` (class-wp-roles.php L149), so a name need not be UTF-8.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RoleName(Vec<u8>);

impl RoleName {
    /// A name, as given.
    pub fn new(name: impl Into<Vec<u8>>) -> Self {
        Self(name.into())
    }

    /// The name's bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The key `$wp_roles->roles[ $role ]` stores it under. PHP turns a canonical decimal string (`"123"`) into the
    /// int `123`; `"0123"` stays a string.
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
}

impl From<&str> for RoleName {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl fmt::Display for RoleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.0))
    }
}
