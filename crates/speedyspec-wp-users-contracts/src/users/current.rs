//! The current user (pluggable.php, user.php and capabilities.php, WordPress 7.2-RC2): the Rust surface over
//! `$current_user`, and the three pluggable functions as ports PHP may rebind.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::UserError;

/// The current user from Rust. During a PHP request the global `$current_user` is authoritative, so an
/// implementation reads and writes it live and caches no user.
pub trait CurrentUser {
    /// `wp_get_current_user()` (pluggable.php L69-L71): the object as PHP holds it.
    fn current(&self) -> Result<HookValue, UserError>;

    /// `get_current_user_id()` (user.php L726-L732): the current user's `ID`, cast to an int.
    fn id(&self) -> Result<i64, UserError>;

    /// `is_user_logged_in()` (pluggable.php L1268-L1272): whether the current user `exists()`.
    fn logged_in(&self) -> Result<bool, UserError>;

    /// `wp_set_current_user( $id, $name )` (pluggable.php L27-L51): the global `$current_user` after the
    /// `set_current_user` action.
    fn set(&self, id: &HookValue, name: &HookValue) -> Result<HookValue, UserError>;

    /// `current_user_can( $capability, ...$args )` (capabilities.php L913-L915).
    fn can(&self, capability: &PhpValue, args: &[HookValue]) -> Result<bool, UserError>;

    /// `current_user_can_for_site( $site_id, $capability, ...$args )` (capabilities.php L939-L949): `site` is kept
    /// as the caller passed it, because WordPress switches with it unvalidated.
    fn can_for_site(
        &self,
        site: &HookValue,
        capability: &PhpValue,
        args: &[HookValue],
    ) -> Result<bool, UserError>;
}

/// `wp_set_current_user( $id, $name = '' )` (pluggable.php L27-L51) as a port PHP may rebind.
pub trait CurrentUserSetter {
    /// What `wp_set_current_user()` returns: the global `$current_user` as it is after `set_current_user`.
    fn wp_set_current_user(&self, id: &HookValue, name: &HookValue)
    -> Result<HookValue, UserError>;
}

/// `wp_get_current_user()` (pluggable.php L69-L71) as a port PHP may rebind.
pub trait CurrentUserGetter {
    /// What `wp_get_current_user()` returns, by default `_wp_get_current_user()`'s answer (user.php L3836-L3885).
    fn wp_get_current_user(&self) -> Result<HookValue, UserError>;
}

/// `is_user_logged_in()` (pluggable.php L1268-L1272) as a port PHP may rebind.
pub trait LoggedInCheck {
    /// What `is_user_logged_in()` returns: whether `wp_get_current_user()`'s object `exists()`.
    fn is_user_logged_in(&self) -> Result<bool, UserError>;
}
