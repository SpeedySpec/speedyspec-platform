#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The classic dashboard, as the admin answers use it: [`DashboardSetup`] (the meta boxes and screen options),
//! [`CommunityEvents`], [`Feeds`] and [`HappyChecks`]. Printing a hook's output is the admin contracts'
//! `ScreenScope::capture_action`, not this crate.

mod checks;
mod error;
mod events;
mod feeds;
mod setup;

pub mod keys;

pub use checks::{BrowserCheck, HappyChecks, PhpCheck, PhpUpdateUrls};
pub use error::{DashboardError, EventsError, FeedError};
pub use events::CommunityEvents;
pub use feeds::{FeedItem, FeedItems, Feeds};
pub use setup::{
    CapturedBox, ClassicCall, DashboardMemento, DashboardSetup, LayoutColumns, MetaBoxContext,
    MetaBoxEntry, MetaBoxLayout, ScreenBoxOption, ScreenBoxes,
};
