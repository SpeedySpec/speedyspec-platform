//! `fetch_feed()`. SimplePie, its transients and `wp_feed_options` live in the implementation.

use crate::FeedError;

/// One feed item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedItem {
    /// `get_title()`, raw.
    pub title: String,
    /// `get_link()`, raw.
    pub link: String,
}

/// The items of a feed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedItems {
    /// `get_item_quantity()`.
    pub quantity: u64,
    /// `get_items( 0, $max )`.
    pub items: Vec<FeedItem>,
}

/// Feed fetching; the feed object is destroyed before the call returns.
pub trait Feeds {
    /// `fetch_feed( $url )`, reading at most `max` items.
    fn fetch(&self, url: &str, max: usize) -> Result<FeedItems, FeedError>;
}
