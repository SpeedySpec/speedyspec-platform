//! The browser and PHP checks of the Site Health and dashboard notices. HTTP and the site transients live in the
//! implementation.

/// `wp_check_browser_version()`'s answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowserCheck {
    /// Whether the browser is Internet Explorer.
    pub is_ie: bool,
    /// Whether the browser is insecure.
    pub insecure: bool,
    /// The browser's name.
    pub name: String,
    /// Where the browser can be updated.
    pub update_url: String,
    /// The browser's icon.
    pub img_src: String,
    /// The browser's icon over HTTPS.
    pub img_src_ssl: String,
}

/// `wp_check_php_version()`'s answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhpCheck {
    /// Whether the version is secure; `None` when the check does not know.
    pub is_secure: Option<bool>,
    /// Whether the version is lower than the minimum a future release requires.
    pub is_lower_than_future_minimum: bool,
    /// The version WordPress recommends.
    pub recommended_version: String,
}

/// The Update PHP URLs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhpUpdateUrls {
    /// `wp_get_update_php_url()`.
    pub update_url: String,
    /// `wp_get_update_php_annotation()`.
    pub annotation: String,
    /// The URL before the `wp_update_php_url` filter.
    pub default_url: String,
    /// `wp_get_direct_php_update_url()`.
    pub direct_url: String,
    /// The PHP version the URLs are for.
    pub php_version: String,
}

/// The checks behind the dashboard's notices.
pub trait HappyChecks {
    /// `wp_check_browser_version()` for the request's user agent; `None` for `false`.
    fn browser(&self, user_agent: &str) -> Option<BrowserCheck>;
    /// `wp_check_php_version()`; `None` for `false`.
    fn php(&self) -> Option<PhpCheck>;
    /// The Update PHP URLs, with the `wp_update_php_url` and `wp_direct_php_update_url` filters applied.
    fn php_update_urls(&self) -> PhpUpdateUrls;
}
