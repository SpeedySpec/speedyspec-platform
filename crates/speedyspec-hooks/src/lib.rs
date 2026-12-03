#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! Hook contract for speedyspec. Contains no storage: backends implement [`Hooks`].

#[cfg(feature = "conformance")]
pub mod conformance;
mod contract;
mod value;

pub use contract::*;
pub use value::{
    Assigned, Key, OpaqueReader, OpaqueWriter, Value, set_opaque_reader, set_opaque_writer,
};
