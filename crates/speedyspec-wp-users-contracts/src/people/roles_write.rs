//! `WP_User::set_role()`.

use crate::{UserError, UserId};

/// Changing a user's role.
pub trait RoleWrites {
    /// `WP_User::set_role( $role )`; an empty `role` leaves the user no role.
    fn set_role(&self, user: UserId, role: &str) -> Result<(), UserError>;
}
