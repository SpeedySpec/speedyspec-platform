//! The site icon the general settings page shows.

/// The site icon.
pub trait SiteIcons {
    /// `get_site_icon_url()` at `size`, or `None` when no icon is set.
    fn icon_url(&self, size: u32) -> Option<String>;

    /// The attachment's alt text (`_wp_attachment_image_alt`).
    fn alt(&self, attachment: u64) -> String;
}
