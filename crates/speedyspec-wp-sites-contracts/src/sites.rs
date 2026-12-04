//! The multisite port the admin shell reads and its plain value.

use speedyspec_wp_users_contracts::UserId;

/// A site as `get_blogs_of_user()` lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserSite {
    /// The blog id.
    pub id: u64,
    /// The site's name (`blogname`).
    pub name: String,
}

/// A user's sites and switching between them. Named `MySites` so it never meets the users area's `Sites`.
///
/// Whether the user is a super admin, and the current blog, come from the users contracts:
/// `Capabilities::is_super_admin` and `Sites::current_blog_id`.
pub trait MySites {
    /// `get_blogs_of_user()`: the user's sites, in key order.
    fn blogs_of_user(&self, user: UserId) -> Vec<UserSite>;

    /// `get_site()`.
    fn site(&self, id: u64) -> Option<UserSite>;

    /// `get_home_url()` for the site.
    fn home_url(&self, id: u64) -> String;

    /// `get_rest_url()` for the site.
    fn rest_url(&self, id: u64) -> String;

    /// `switch_to_blog()`.
    fn switch_to(&self, id: u64);

    /// `restore_current_blog()`.
    fn restore(&self);

    /// `get_network()->site_name`: the network's name, or `None` when there is no network (a single site).
    fn network_name(&self) -> Option<String> {
        None
    }
}
