//! The `wp_users` row as a plain value, and the fields WordPress looks a user up by.

use std::fmt;

use crate::UserId;

/// The columns of `wp_users` every install has, in table order (schema.php L193-L207).
pub const USER_COLUMNS: [&str; 10] = [
    "ID",
    "user_login",
    "user_pass",
    "user_nicename",
    "user_email",
    "user_url",
    "user_registered",
    "user_activation_key",
    "user_status",
    "display_name",
];

/// A secret column's bytes (`user_pass`, `user_activation_key`). `Debug` prints `Redacted(..)`, and there is no
/// `Display`, so a log line never carries a hash.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Redacted(Vec<u8>);

impl Redacted {
    /// The secret, as stored.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// The stored bytes, for the code that must read them.
    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Redacted(..)")
    }
}

/// Overwrites the secret with zeros before its memory is freed, so a freed hash or key isn't left behind for a later
/// allocation to read. Volatile writes, so the compiler cannot drop them as dead stores; the crate takes no
/// dependency (such as `zeroize`) for this.
impl Drop for Redacted {
    fn drop(&mut self) {
        for byte in self.0.iter_mut() {
            // SAFETY: `byte` is a valid, aligned, exclusive reference into the vector's initialised bytes.
            unsafe { std::ptr::write_volatile(byte, 0) };
        }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    }
}

/// One `wp_users` row (schema.php L192-L227): bytes, as `$wpdb` reads them, with the multisite columns where the
/// table has them and any column a plugin added. A plain value: it knows nothing about where it is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    /// `ID`.
    pub id: UserId,
    /// `user_login`.
    pub login: Vec<u8>,
    /// `user_pass`, a password hash.
    pub pass: Redacted,
    /// `user_nicename`.
    pub nicename: Vec<u8>,
    /// `user_email`.
    pub email: Vec<u8>,
    /// `user_url`.
    pub url: Vec<u8>,
    /// `user_registered`, the stored text (`0000-00-00 00:00:00` included).
    pub registered: Vec<u8>,
    /// `user_activation_key`.
    pub activation_key: Redacted,
    /// `user_status`.
    pub status: i64,
    /// `display_name`.
    pub display_name: Vec<u8>,
    /// `spam`, only where the table has the multisite columns.
    pub spam: Option<i64>,
    /// `deleted`, only where the table has the multisite columns.
    pub deleted: Option<i64>,
    /// The columns a plugin added, by name, in table order; `None` is SQL `NULL`.
    pub extra: Vec<(Vec<u8>, Option<Vec<u8>>)>,
}

/// A field `WP_User::get_data_by()` looks a user up by (class-wp-user.php L229-L251).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UserField {
    /// `id` (or `ID`): the `ID` column, never cached by field.
    Id,
    /// `slug`: `user_nicename`.
    Slug,
    /// `email`: `user_email`.
    Email,
    /// `login`: `user_login`.
    Login,
}

impl UserField {
    /// The column the lookup's statement compares.
    pub fn column(self) -> &'static str {
        match self {
            UserField::Id => "ID",
            UserField::Slug => "user_nicename",
            UserField::Email => "user_email",
            UserField::Login => "user_login",
        }
    }

    /// The object cache group mapping the field's value to an id, or `None` for the id itself.
    pub fn cache_group(self) -> Option<&'static str> {
        match self {
            UserField::Id => None,
            UserField::Slug => Some("userslugs"),
            UserField::Email => Some("useremail"),
            UserField::Login => Some("userlogins"),
        }
    }
}
