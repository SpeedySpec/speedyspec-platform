#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The registered and queued scripts and styles (`WP_Dependencies`) and script modules, as the admin shell reads them.

mod dependencies;

pub mod keys;

pub use dependencies::{Dependencies, Dependency, DependencyKind, ScriptModules};
