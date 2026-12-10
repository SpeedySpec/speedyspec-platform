//! What the admin shell reads about a user beyond the `wp_users` row: the user's locale, avatar and `wp_user_settings`
//! (l10n.php, link-template.php and option.php, WordPress 7.2-RC2), and `get_user_option()` (user.php). The display
//! name comes from the `wp_users` row through [`Users::user_by`](crate::Users::user_by).

use speedyspec_php_serialize::PhpValue;

use crate::{UserError, UserId};

/// A user's locale, avatar and per-user settings, the ones the admin shell reads and saves.
pub trait UserProfiles {
    /// `get_user_locale( $user )`, its `locale` filter included.
    fn user_locale(&self, user: UserId) -> Result<String, UserError>;
    /// `get_avatar_url( $user )`, its `pre_get_avatar_data` and `get_avatar_url` filters included.
    fn avatar_url(&self, user: UserId) -> Result<String, UserError>;
    /// `get_user_setting( $name )` for `user`; `None` when it isn't set.
    fn user_setting(&self, user: UserId, name: &str) -> Result<Option<String>, UserError>;
    /// `set_user_setting( $name, $value )` for `user`, or `delete_user_setting( $name )` when `value` is `None`;
    /// what WordPress answers.
    fn set_user_setting(
        &self,
        user: UserId,
        name: &str,
        value: Option<&str>,
    ) -> Result<bool, UserError>;

    /// `get_user_option( $option, $user_id )` (user.php): the site's prefixed user meta, else the global one,
    /// through the `get_user_option_{$option}` filter, as `auth_redirect()` reads `use_ssl` (pluggable.php L1286-L1356).
    /// `user` is as the caller passed it. Defaults to `false`, the answer for an unset option.
    fn user_option(&self, option: &str, user: &PhpValue) -> Result<PhpValue, UserError> {
        let _ = (option, user);
        Ok(PhpValue::Bool(false))
    }
}
