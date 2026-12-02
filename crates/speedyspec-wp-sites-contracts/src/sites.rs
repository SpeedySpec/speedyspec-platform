//! The multisite port the admin shell reads and its plain value.

/// A site as `get_blogs_of_user()` lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserSite {
    /// The blog id.
    pub id: u64,
    /// The site's name (`blogname`).
    pub name: String,
}

/// A user's sites and switching between them. Named `MySites` so it never meets the users area's `Sites`.
pub trait MySites {
    /// `get_blogs_of_user()`: the user's sites, in key order.
    fn blogs_of_user(&self, user: u64) -> Vec<UserSite>;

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
}
