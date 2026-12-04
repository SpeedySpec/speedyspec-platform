//! The repository over `wp_users`.

use crate::{User, UserChanges, UserError, UserField, UserId};

/// The users table, `wp_users` (Repository).
///
/// The reads WordPress makes when it loads users, and the writes `wp_insert_user()`, `wp_update_user()`,
/// `wp_set_password()` and `wp_delete_user()` make through `$wpdb`.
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

    /// `$wpdb->insert( $wpdb->users, $data )` with no formats, then `(int) $wpdb->insert_id` (user.php L2668-L2669):
    /// `UserId(0)` when the insert failed, as RC2 reads it.
    fn insert(&self, row: &UserChanges) -> Result<UserId, UserError>;

    /// `$wpdb->update( $wpdb->users, $data, array( 'ID' => $user_id ) )` (user.php L2662), the id an int with no
    /// format, so the statement quotes it. Only the given columns change.
    fn update(&self, id: UserId, changes: &UserChanges) -> Result<(), UserError>;

    /// `$wpdb->delete( $wpdb->users, array( 'ID' => $id ) )` (wp-admin/includes/user.php L452): `true` when a row was
    /// deleted.
    fn delete(&self, id: UserId) -> Result<bool, UserError>;

    /// `SELECT ID FROM {users} WHERE user_nicename = %s AND user_login != %s LIMIT 1` (user.php L2392-L2396): the
    /// user other than `login` whose nicename is `nicename`. Case follows the engine's collation.
    fn nicename_owner(&self, nicename: &[u8], login: &[u8]) -> Result<Option<UserId>, UserError>;
}
