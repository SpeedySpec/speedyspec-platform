#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's taxonomy contracts: the taxonomy registry's state and source, its ports and errors.
//!
//! - [`TaxonomyState`] holds a `WP_Taxonomy` object's properties as PHP holds them, in [`PROPERTIES`] order, and
//!   [`TaxonomyObject`] pairs it with its registry key ([`TaxonomyName`], bytes, as PHP's strings are).
//! - [`Taxonomies`] is the registry as a read-only source: PHP's `$wp_taxonomies`, or the Rust registry.
//! - [`TaxonomyError`] is a failure; [`TermError`] is a `WP_Error` WordPress answers, as a value.
//! - [`Translator`], [`Formatting`], [`Notices`], [`RequestContext`], [`Rewrite`], [`RestControllers`],
//!   [`ThemeSupports`], [`DefaultTerms`] and [`Attachments`] are the ports the implementations call out through.

mod choices;
#[cfg(feature = "conformance")]
pub mod conformance;
mod error;
mod keys;
mod names;
mod ports;
mod source;
mod state;
mod terms;

pub use choices::{TermChoice, TermChoices};
pub use error::{TaxonomyError, TermError};
pub use keys::{
    ATTACHMENTS, DEFAULT_TERMS, FORMATTING, NOTICES, REQUEST_CONTEXT, REST_CONTROLLERS, REWRITE,
    TAXONOMIES, TERM_CHOICES, TERM_WRITES, TERMS, THEME_SUPPORTS, TRANSLATOR,
};
pub use names::TaxonomyName;
pub use ports::{
    Attachments, DefaultTerms, Formatting, Notices, RequestContext, RestControllers, Rewrite,
    ThemeSupports, Translator,
};
pub use source::{FieldRow, Taxonomies};
pub use state::{PROPERTIES, TaxonomyObject, TaxonomyState};
pub use terms::{
    Term, TermDeleted, TermIds, TermLookup, TermRefusal, TermWriteError, TermWrites, Terms,
};
