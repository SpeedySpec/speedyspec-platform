//! The users the admin shell shows: a user's display name, locale, avatar and `wp_user_settings`
//! (user.php, l10n.php, link-template.php and option.php, WordPress 7.2-RC2).

use crate::{UserError, UserId};

/// What the admin shell reads about a user, and the per-user settings it saves.
pub trait Users {
    /// The user's `display_name`; `None` when there is no such user.
    fn display_name(&self, user: UserId) -> Result<Option<String>, UserError>;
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
}
