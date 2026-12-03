//! The Rust surfaces of roles and capabilities.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{RoleEntry, RoleSet, SiteId, UserError};

/// The role definitions, read from Rust (a native path, or a runtime feature).
pub trait Roles {
    /// One site's roles, in stored order.
    fn roles(&self, site: SiteId) -> Result<RoleSet, UserError>;

    /// One role of a site, or `None`.
    fn role(&self, site: SiteId, name: &[u8]) -> Result<Option<RoleEntry>, UserError>;
}

/// Capability mapping and the super admins (capabilities.php). Later releases add the user checks (`user_can()` and
/// the rest), each with a default body, so a minor release breaks no implementor.
pub trait Capabilities {
    /// `map_meta_cap( $cap, $user_id, ...$args )`: the primitive capabilities a user needs, after the `map_meta_cap`
    /// filter, as the filter returned them (usually a list of names, but a callback may return anything). `user_id`
    /// is kept as given, because WordPress compares it strictly; `args` may hold objects (a `WP_Post`, a block editor
    /// context).
    fn map_meta_cap(
        &self,
        cap: &PhpValue,
        user_id: &PhpValue,
        args: &[HookValue],
    ) -> Result<HookValue, UserError>;

    /// `is_super_admin( $user_id )`; a falsy `user` means the current user.
    fn is_super_admin(&self, user: &PhpValue) -> Result<bool, UserError>;

    /// `user_can( $user, $capability, ...$args )` (capabilities.php L1052-L1077): `user` is an id or a `WP_User`.
    /// Defaults to `false` (fail closed) until an implementation answers it.
    fn user_can(
        &self,
        user: &HookValue,
        capability: &PhpValue,
        args: &[HookValue],
    ) -> Result<bool, UserError> {
        let _ = (user, capability, args);
        Ok(false)
    }

    /// `author_can( $post, $capability, ...$args )`: whether the post's author has the capability. Defaults to
    /// `false`.
    fn author_can(
        &self,
        post: &HookValue,
        capability: &PhpValue,
        args: &[HookValue],
    ) -> Result<bool, UserError> {
        let _ = (post, capability, args);
        Ok(false)
    }

    /// `user_can_for_site( $user, $site_id, $capability, ...$args )`. Defaults to `false`.
    fn user_can_for_site(
        &self,
        user: &HookValue,
        site: &PhpValue,
        capability: &PhpValue,
        args: &[HookValue],
    ) -> Result<bool, UserError> {
        let _ = (user, site, capability, args);
        Ok(false)
    }
}
