#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! A user's sites, a site's URLs and switching between sites, as the admin shell reads them.

mod sites;

pub mod keys;

pub use sites::{MySites, UserSite};
