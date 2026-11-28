//! What the query classes report when they cannot do as WordPress does.

use std::fmt;

/// A failure a query operation cannot hide. WordPress's query classes return `false` or a string for the rest.
#[derive(Debug)]
pub enum QueryError {
    /// A hook callback (`get_meta_sql`, `get_date_sql`, `date_query_valid_columns`,
    /// `meta_query_find_compatible_table_alias`) failed, or an argument could not be used.
    Hook(String),
    /// The database reported a failure (`$wpdb->prepare()`, `$wpdb->esc_like()`).
    Database(String),
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryError::Hook(e) => write!(f, "a hook failed: {e}"),
            QueryError::Database(e) => write!(f, "the database failed: {e}"),
        }
    }
}

impl std::error::Error for QueryError {}
