#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's query classes contracts: the meta query and date query states, their ports and errors.
//!
//! - [`MetaQueryState`] and [`MetaQueries`] split `WP_Meta_Query` into its data and its operations.
//! - [`DateQueryState`] and [`DateQueries`] do the same for `WP_Date_Query`.
//! - [`DateParser`], [`Escaper`], [`Notices`], [`MetaTables`] and [`ObjectStrings`] are the ports the
//!   implementations call out through.
//! - [`ClauseSql`] and the other SQL text the operations take and give are bytes, as PHP's strings are.

#[cfg(feature = "conformance")]
pub mod conformance;
mod date;
mod error;
mod keys;
mod meta;
mod ports;

pub use date::{DateQueries, DateQueryState};
pub use error::QueryError;
pub use keys::{DATE_QUERIES, META_QUERIES};
pub use meta::{ClauseSql, MetaQueries, MetaQueryState};
pub use ports::{DateParser, Escaper, MetaTables, Notices, ObjectStrings};
