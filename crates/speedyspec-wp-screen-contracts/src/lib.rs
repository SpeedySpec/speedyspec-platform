#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The current admin screen, as `WP_Screen` and `set_current_screen()` keep it.

mod screens;

pub mod keys;

pub use screens::{ScreenInfo, Screens};
