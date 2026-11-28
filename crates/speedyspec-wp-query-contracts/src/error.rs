//! What the query classes report when they cannot do as WordPress does.

use std::fmt;

/// A failure a query operation cannot hide. WordPress's query classes return `false` or a string for the rest.
#[derive(Debug)]
pub enum QueryError {
    /// A hook callback (`get_meta_sql`, `get_date_sql`, `date_query_valid_columns`,
    /// `meta_query_find_compatible_table_alias`) failed.
    Hook(String),
    /// The database reported a failure (`$wpdb->prepare()`, `$wpdb->esc_like()`).
    Database(String),
    /// The options API failed: `get_option()` of `start_of_week` (`_wp_mysql_week()`), `timezone_string` and
    /// `gmt_offset` (`wp_timezone_string()`) or `blog_charset` (`esc_html()`), which the date query reads.
    Options(String),
    /// A PHP `TypeError` WordPress's own code raises for a malformed query, with PHP's message: `trim()` of an
    /// array `key`, `count()` of a string `key` under `compare_key` `IN`, `addcslashes()` of an array `value` under
    /// `LIKE` (class-wp-meta-query.php L671-L755); `mktime()` of a non-numeric `year`, `str_contains()` of an array
    /// `column`, `strtoupper()` of an array `relation` (class-wp-date-query.php L318, L353, L503, L1068).
    Type(String),
    /// A PHP throwable other than a `TypeError` that WordPress's own code raises, with its class and message:
    /// `Error` (`Cannot use a scalar value as an array` when `sanitize_query()` is given a scalar), or
    /// `DateInvalidTimeZoneException` from `new DateTimeZone()` for a bad `timezone_string` (functions.php L157).
    Thrown {
        /// The throwable's class.
        class: String,
        /// Its message.
        message: String,
    },
    /// Work WordPress never finishes: `WP_Date_Query::sanitize_query()` given a clause whose `column` or
    /// `compare` is an array without its own `column` or `compare` treats it as a nested query that inherits it
    /// again, without end, until PHP's memory runs out (a fatal error nothing can catch).
    Recursion(String),
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryError::Hook(e) => write!(f, "a hook failed: {e}"),
            QueryError::Database(e) => write!(f, "the database failed: {e}"),
            QueryError::Options(e) => write!(f, "the options API failed: {e}"),
            QueryError::Type(e) => f.write_str(e),
            QueryError::Thrown { class, message } => write!(f, "{class}: {message}"),
            QueryError::Recursion(e) => write!(f, "endless recursion: {e}"),
        }
    }
}

impl std::error::Error for QueryError {}
