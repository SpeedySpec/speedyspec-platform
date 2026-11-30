#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's query classes contracts: the meta query, date query and `WP_Query` parse states, their ports and
//! errors.
//!
//! - [`MetaQueryState`] and [`MetaQueries`] split `WP_Meta_Query` into its data and its operations.
//! - [`DateQueryState`] and [`DateQueries`] do the same for `WP_Date_Query`.
//! - [`DateParser`], [`Escaper`], [`Notices`], [`MetaTables`] and [`ObjectStrings`] are the ports the
//!   implementations call out through.
//! - [`QueryState`] (with its [`QueryFlags`]) and [`QueryParser`] do the same for `WP_Query`'s parse side: every
//!   property as the object holds it, [`Slot`]'s `None` standing for one `unset()` removed.
//! - [`PostObjects`], [`Request`], [`Formatting`], [`Translator`] and [`ObjectValues`] are the ports the parser
//!   reaches PHP and the other seams through; [`TaxQuery`], [`Terms`] and [`Users`] reach code not ported yet.
//! - [`QueryRunner`] is `WP_Query`'s run side over the same state: `query()`, `get_posts()`, `set_found_posts()`,
//!   `generate_cache_key()` and the deprecated lazy-load methods. [`Clauses`] is the seven pieces `get_posts()`
//!   builds and filters.
//! - [`PostMimeTypes`], [`SqlText`], [`QueryClock`] and [`HookRegistry`] are the ports `get_posts()` adds;
//!   [`Comments`] and [`MenuItems`] reach the comment functions and the menu item cache, not ported yet.
//! - [`ClauseSql`] and the other SQL text the operations take and give are bytes, as PHP's strings are.

#[cfg(feature = "conformance")]
pub mod conformance;
mod date;
mod error;
mod keys;
mod meta;
mod ports;
mod query;
mod run;
mod unported;

pub use date::{DateQueries, DateQueryState};
pub use error::QueryError;
pub use keys::{
    COMMENTS, DATE_QUERIES, META_QUERIES, QUERY_PARSER, QUERY_RUNNER, TAX_QUERY, TERMS, USERS,
};
pub use meta::{ClauseSql, MetaQueries, MetaQueryState};
pub use ports::{
    DateParser, Escaper, Formatting, HookRegistry, MetaTables, Notices, ObjectStrings,
    ObjectValues, PostMimeTypes, PostObjects, QueryClock, Request, SqlText, Translator,
};
pub use query::{QueryFlags, QueryParser, QueryState, Slot};
pub use run::{Clauses, QueryRunner};
pub use unported::{Comments, MenuItems, ParsedTaxQuery, QueryVarTaxonomy, TaxQuery, Terms, Users};
