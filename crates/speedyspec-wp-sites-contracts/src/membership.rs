//! A user's membership of sites, as the admin's users screens read and change it (ms-functions.php).

use speedyspec_wp_users_contracts::{UserError, UserId};

use crate::SiteError;

/// A user's membership of the network's sites.
pub trait SiteMembership {
    /// `is_user_member_of_blog()`.
    fn is_member(&self, user: UserId, blog: u64) -> Result<bool, UserError>;

    /// `array_keys( get_blogs_of_user() )`.
    fn blogs_of_user(&self, user: UserId) -> Result<Vec<u64>, UserError>;

    /// `remove_user_from_blog()`.
    fn remove_from_blog(&self, user: UserId, blog: u64) -> Result<bool, UserError>;

    /// `add_existing_user_to_blog( [ user_id, role ] )` on the current site; the inner `Err` is its `WP_Error`.
    fn add_existing(&self, user: UserId, role: &str) -> Result<Result<(), SiteError>, UserError>;

    /// `wp_is_large_network( 'users' )`.
    fn is_large_network_users(&self) -> Result<bool, UserError>;
}
