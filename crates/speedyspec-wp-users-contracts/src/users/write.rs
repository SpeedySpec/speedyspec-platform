//! Writing users: the column map a repository write receives, the write surface and `wp_set_password()`'s port.

use std::fmt;

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{UserError, UserWriteError};

/// The columns `wp_insert_user()` and `wp_update_user()` hand `$wpdb->insert()` and `$wpdb->update()`: the array
/// `wp_pre_insert_user_data` answers (user.php L2615-L2630), in the order the filter answered it, so a column a
/// plugin added is written and one it removed is left alone.
///
/// `Debug` prints `user_pass` and `user_activation_key` as `Redacted(..)`.
#[derive(Clone, PartialEq, Default)]
pub struct UserChanges(pub Vec<(Vec<u8>, PhpValue)>);

impl UserChanges {
    /// The changes an array holds, each key as its bytes (an int key as its decimal text); `None` for anything but an
    /// array.
    pub fn from_php(data: &PhpValue) -> Option<UserChanges> {
        match data {
            PhpValue::Array(entries) => Some(UserChanges(
                entries
                    .iter()
                    .map(|(key, value)| {
                        let column = match key {
                            PhpKey::Str(name) => name.clone(),
                            PhpKey::Int(n) => n.to_string().into_bytes(),
                        };
                        (column, value.clone())
                    })
                    .collect(),
            )),
            _ => None,
        }
    }

    /// A column's value, `None` when it isn't set.
    pub fn get(&self, column: &[u8]) -> Option<&PhpValue> {
        self.0.iter().find(|(c, _)| c == column).map(|(_, v)| v)
    }
}

/// The columns whose values `Debug` hides.
pub(crate) fn is_secret(column: &[u8]) -> bool {
    column == b"user_pass" || column == b"user_activation_key"
}

/// A value printed as `Redacted(..)`.
pub(crate) struct Hidden;

impl fmt::Debug for Hidden {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Redacted(..)")
    }
}

impl fmt::Debug for UserChanges {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_list();
        for (column, value) in &self.0 {
            let name = String::from_utf8_lossy(column);
            if is_secret(column) {
                list.entry(&(name, Hidden));
            } else {
                list.entry(&(name, value));
            }
        }
        list.finish()
    }
}

/// What `wp_insert_user()`, `wp_update_user()` and `wp_create_user()` answer: the user's id, or the `WP_Error`.
pub type UserWriteResult = Result<i64, UserWriteError>;

/// Writing users from Rust, each method a WordPress 7.2-RC2 function (Command).
///
/// Values cross as WordPress passes them; a live `WP_User` or `WP_Error` crosses as a [`HookValue`].
pub trait UserWrites {
    /// `wp_insert_user( $userdata )` (user.php L2252-L2746), given the array after RC2's object conversion
    /// (L2255-L2298).
    fn insert_user(&self, userdata: &PhpValue) -> Result<UserWriteResult, UserError>;
    /// `wp_update_user( $userdata )` (user.php L2764-L3011), given the array after L2765-L2769.
    fn update_user(&self, userdata: &PhpValue) -> Result<UserWriteResult, UserError>;
    /// `wp_create_user( $username, $password, $email )` (user.php L3029-L3041).
    fn create_user(
        &self,
        username: &PhpValue,
        password: &PhpValue,
        email: &PhpValue,
    ) -> Result<UserWriteResult, UserError>;
    /// `wp_delete_user( $id, $reassign )` (wp-admin/includes/user.php L351-L472).
    fn delete_user(&self, id: &PhpValue, reassign: &PhpValue) -> Result<bool, UserError>;
    /// `get_editable_roles()` (wp-admin/includes/user.php L274-L287): the `editable_roles` filter's answer.
    fn editable_roles(&self) -> Result<HookValue, UserError>;
    /// `username_exists( $username )` (user.php L2109-L2127): the filter's answer as it is.
    fn username_exists(&self, username: &PhpValue) -> Result<HookValue, UserError>;
    /// `email_exists( $email )` (user.php L2141-L2159): the filter's answer as it is.
    fn email_exists(&self, email: &PhpValue) -> Result<HookValue, UserError>;
    /// `validate_username( $username )` (user.php L2170-L2183): the filter's answer as it is.
    fn validate_username(&self, username: &PhpValue) -> Result<HookValue, UserError>;
    /// `register_new_user( $user_login, $user_email )` (user.php L3580-L3694): the id, or the `WP_Error`.
    fn register_new_user(&self, login: &PhpValue, email: &PhpValue)
    -> Result<HookValue, UserError>;
    /// `wp_send_new_user_notifications( $user_id, $notify )` (user.php L3710-L3712).
    fn send_new_user_notifications(
        &self,
        user_id: &PhpValue,
        notify: &PhpValue,
    ) -> Result<(), UserError>;
    /// `send_confirmation_on_profile_email( $user_id )` (user.php L3898-L4006): `false`, or `null`.
    fn send_confirmation_on_profile_email(&self, user_id: &PhpValue)
    -> Result<PhpValue, UserError>;
    /// `new_user_email_admin_notice()` (user.php L4021-L4041).
    fn new_user_email_admin_notice(&self) -> Result<(), UserError>;
    /// `wp_register_persisted_preferences_meta()` (user.php L5274-L5307).
    fn register_persisted_preferences_meta(&self) -> Result<(), UserError>;
}

/// pluggable.php's `wp_set_password( $password, $user_id )` (L3114-L3146) as a port PHP may rebind.
pub trait PasswordSetter {
    /// Hashes `password`, stores it and clears `user_activation_key`, then fires `wp_set_password` with the user as it
    /// was before.
    fn set_password(&self, password: &PhpValue, user_id: &PhpValue) -> Result<(), UserError>;
}
