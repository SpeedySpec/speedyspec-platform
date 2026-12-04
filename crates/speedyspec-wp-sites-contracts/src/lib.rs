#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! A user's sites, a site's URLs and switching between sites, as the admin shell reads them, plus a user's membership, signups and language packs for the people screens.

mod error;
mod language_packs;
mod membership;
mod signups;
mod sites;

pub mod keys;

pub use error::SiteError;
pub use keys::{LANGUAGE_PACKS, SIGNUPS, SITE_MEMBERSHIP};
pub use language_packs::LanguagePacks;
pub use membership::SiteMembership;
pub use signups::{SignupCheck, Signups};
pub use sites::{MySites, UserSite};
