#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's theme API (`wp_get_theme()`, `wp_get_themes()`, `switch_theme()`, `delete_theme()` and the rest) as
//! one port the admin calls.

mod error;
mod theme;

pub mod keys;

pub use error::ThemeError;
pub use keys::THEMES;
pub use theme::{ThemeData, ThemeDeleteOutcome, Themes};
