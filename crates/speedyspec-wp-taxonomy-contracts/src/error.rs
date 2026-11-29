//! What the taxonomy API reports: the failures it cannot hide, and the `WP_Error`s WordPress answers.

use std::fmt;

/// A failure a taxonomy operation cannot hide. Where WordPress answers a `WP_Error`, the operation answers a
/// [`TermError`] instead, as a value.
#[derive(Debug)]
#[non_exhaustive]
pub enum TaxonomyError {
    /// A hook callback failed (`register_taxonomy_args`, `taxonomy_labels_{$taxonomy}`, `registered_taxonomy` and
    /// the rest).
    Hook(String),
    /// The database reported a failure.
    Database(String),
    /// The options API failed (`permalink_structure`, `category_base`, `tag_base`, `default_term_{$taxonomy}`).
    Options(String),
    /// The object cache failed.
    Cache(String),
    /// A PHP `TypeError` WordPress's own code raises, with PHP's message: `strlen()` of an array name in
    /// `register_taxonomy()` (taxonomy.php L537).
    Type(String),
    /// A PHP throwable other than a `TypeError` that WordPress's own code raises, with its class and message
    /// (`Error`, for `$wp->remove_query_var()` with no `$wp`).
    Thrown {
        /// The throwable's class.
        class: String,
        /// Its message.
        message: String,
    },
}

impl fmt::Display for TaxonomyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaxonomyError::Hook(e) => write!(f, "a hook failed: {e}"),
            TaxonomyError::Database(e) => write!(f, "the database failed: {e}"),
            TaxonomyError::Options(e) => write!(f, "the options API failed: {e}"),
            TaxonomyError::Cache(e) => write!(f, "the object cache failed: {e}"),
            TaxonomyError::Type(e) => f.write_str(e),
            TaxonomyError::Thrown { class, message } => write!(f, "{class}: {message}"),
        }
    }
}

impl std::error::Error for TaxonomyError {}

/// A `WP_Error` the taxonomy API answers, with WordPress 7.2-RC2's code and English message. A value, not a
/// failure: the caller gets it where WordPress returns `new WP_Error( … )`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TermError {
    /// `register_taxonomy()` given an empty name or one over 32 bytes (taxonomy.php L537).
    TaxonomyLengthInvalid,
    /// `unregister_taxonomy()` of a taxonomy that is not registered (taxonomy.php L619).
    InvalidTaxonomy,
    /// `unregister_taxonomy()` of a built-in taxonomy (taxonomy.php L626).
    BuiltinTaxonomy,
}

impl TermError {
    /// The `WP_Error` code.
    pub fn code(&self) -> &'static str {
        match self {
            TermError::TaxonomyLengthInvalid => "taxonomy_length_invalid",
            TermError::InvalidTaxonomy | TermError::BuiltinTaxonomy => "invalid_taxonomy",
        }
    }

    /// The `WP_Error` message, in WordPress's English (translation goes through the `Translator` port).
    pub fn message(&self) -> &'static str {
        match self {
            TermError::TaxonomyLengthInvalid => {
                "Taxonomy names must be between 1 and 32 characters in length."
            }
            TermError::InvalidTaxonomy => "Invalid taxonomy.",
            TermError::BuiltinTaxonomy => "Unregistering a built-in taxonomy is not allowed.",
        }
    }
}

impl fmt::Display for TermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code(), self.message())
    }
}
