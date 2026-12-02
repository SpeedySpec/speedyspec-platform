//! The repository over `wp_users`.

use crate::{User, UserError, UserField, UserId};

/// The users table, `wp_users` (Repository).
///
/// This release holds the reads WordPress makes when it loads users. The writes (`wp_insert_user()`,
/// `wp_update_user()`, `wp_delete_user()`) and the counts arrive with a later release.
pub trait UserRepository {
    /// The engine the repository reads (`mysql`, `postgres`, `sqlite`, `memory`), for messages and tests.
    fn engine(&self) -> String;

    /// The first row whose `field` equals `value`: `SELECT * FROM {users} WHERE {column} = %s LIMIT 1`, the value
    /// passed as a string, the id included (class-wp-user.php L265-L270). `None` when no row matches.
    ///
    /// The table has no unique index on `user_login`, so two rows may match; the repository answers one of them, as
    /// `LIMIT 1` does. Case follows the engine's collation (MySQL's is case-insensitive).
    fn find_by(&self, field: UserField, value: &[u8]) -> Result<Option<User>, UserError>;

    /// The rows for `ids` that exist: `SELECT * FROM {users} WHERE ID IN (1,2)`, the list joined with `,` and no
    /// spaces (pluggable.php L142-L144). The order is the engine's.
    fn find_many(&self, ids: &[UserId]) -> Result<Vec<User>, UserError>;
}
