//! The repository over one site's role definitions.

use speedyspec_php_serialize::PhpValue;

use crate::{SiteId, UserError};

/// One site's role definitions, the `{$prefix}user_roles` option (Repository).
///
/// The key is `WP_Roles::$role_key`, which WordPress builds from `$wpdb->get_blog_prefix()` (class-wp-roles.php
/// L322), so the caller passes it rather than the store deriving it. The values are the option's, as stored.
pub trait RoleStore {
    /// The stored roles, or `array()` when the option is absent (`get_option( $key, array() )`, L345).
    fn load(&self, site: SiteId, key: &[u8]) -> Result<PhpValue, UserError>;

    /// Writes the roles (`update_option( $key, $roles, $autoload )`, L161, L193, L215, L236). `autoload` is `None`
    /// where WordPress passes none.
    fn save(
        &self,
        site: SiteId,
        key: &[u8],
        roles: &PhpValue,
        autoload: Option<bool>,
    ) -> Result<(), UserError>;
}
