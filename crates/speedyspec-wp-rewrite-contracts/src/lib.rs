#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! Ports and Adapters: this crate holds the ports and the plain values; implementations live elsewhere and are
//! replaceable. [`RewriteState`] is a plain object that knows nothing about how it is stored; [`RewriteStateSource`]
//! and [`RewriteOptions`] are the Repositories behind it.

mod error;
mod ports;
mod values;

pub mod keys;

pub use error::RewriteError;
pub use ports::{
    Multisite, PageHierarchy, PageUris, Permalinks, PostLookup, PostTypes, PublicQueryVars,
    RandomContentRedirects, Rewrite, RewriteOptions, RewriteStateSource, SiteTranslations,
    SiteUrls, Taxonomies, ViewablePosts, WpLoaded,
};
pub use values::{
    PageRow, PostRef, PostStatusFlags, QueryableTaxonomy, RandomablePostType, RewriteState,
    UriIndex,
};
