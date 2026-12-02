//! The Rust read surface of users.

use speedyspec_php_serialize::PhpValue;

use crate::{User, UserError, UserField};

/// Reading users from Rust (a native path, or a runtime feature), through the object cache as WordPress does.
pub trait Users {
    /// `WP_User::get_data_by( $field, $value )` (class-wp-user.php L205-L274): the cache entry or the row, as the
    /// `stdClass` WordPress returns, or `None` where it returns `false`. `field` and `value` are as a caller passed
    /// them, since WordPress's checks (`'ID'` is `'id'`, `is_numeric()`, `trim()`) depend on their types.
    fn data_by(&self, field: &PhpValue, value: &PhpValue) -> Result<Option<PhpValue>, UserError>;

    /// The same path for a known field and value, mapped to a [`User`].
    fn user_by(&self, field: UserField, value: &[u8]) -> Result<Option<User>, UserError>;
}
