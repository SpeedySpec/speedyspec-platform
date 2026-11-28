//! The ports the query implementations call out through.

/// Date parsing, as `WP_Date_Query::build_mysql_datetime()` uses PHP's `date_create()` (class-wp-date-query.php L896).
pub trait DateParser {
    /// `date_create( $text, $tz )` formatted `Y-m-d H:i:s`, `None` when PHP's parser fails.
    fn parse(&self, text: &str, timezone: &str) -> Option<String>;
}

/// The notice channel: `_doing_it_wrong()`, which both query classes call for a malformed query.
pub trait Notices {
    /// `_doing_it_wrong( $function, $message, $version )`.
    fn doing_it_wrong(&self, function: &str, message: &str, version: &str);
}
