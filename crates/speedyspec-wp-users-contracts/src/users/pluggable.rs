//! pluggable.php's user functions as ports, so PHP may bind its own and every caller reaches it.

use speedyspec_wp_hooks_contracts::HookValue;

use crate::UserError;

/// `get_userdata( $user_id )` (pluggable.php L74-L80): a `WP_User`, or `false`.
pub trait UserById {
    /// What `get_userdata()` returns for `user_id`, as the caller passed it.
    fn get_userdata(&self, user_id: &HookValue) -> Result<HookValue, UserError>;
}

/// `get_user_by( $field, $value )` (pluggable.php L88-L114): a `WP_User`, or `false`.
pub trait UserByField {
    /// What `get_user_by()` returns for `field` and `value`, as the caller passed them.
    fn get_user_by(&self, field: &HookValue, value: &HookValue) -> Result<HookValue, UserError>;
}

/// `cache_users( $user_ids )` (pluggable.php L121-L148): warms the user and user meta caches.
pub trait UserCacheWarmer {
    /// Caches the users in `ids` that aren't cached yet.
    fn cache_users(&self, ids: &HookValue) -> Result<(), UserError>;
}
