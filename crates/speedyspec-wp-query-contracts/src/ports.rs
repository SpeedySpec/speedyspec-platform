//! The ports the query implementations call out through.

/// Date parsing, as `WP_Date_Query::build_mysql_datetime()` uses PHP's `date_create()` (class-wp-date-query.php L896).
///
/// The date query also asks it for `"now"`: in the site's time zone for `current_time( 'Y' )` (functions.php L92),
/// and in `UTC` for the current year `mktime()` assumes when it is given a null year (PHP's default time zone, which
/// WordPress sets to UTC). An implementation answers from the request's clock.
pub trait DateParser {
    /// `date_create( $text, $tz )` formatted `Y-m-d H:i:s`, `None` when PHP's parser fails.
    fn parse(&self, text: &str, timezone: &str) -> Option<String>;
}

/// The notice channel: `_doing_it_wrong()`, which both query classes call for a malformed query.
pub trait Notices {
    /// `_doing_it_wrong( $function, $message, $version )`.
    fn doing_it_wrong(&self, function: &str, message: &str, version: &str);
}

/// The metadata tables `_get_meta_table()` (meta.php L1353) knows: `$wpdb->{$type}meta` when it is set.
///
/// wpdb sets the core meta tables (`postmeta`, `commentmeta`, `termmeta`, `usermeta`, and on multisite `blogmeta`
/// and `sitemeta`), and a plugin registers its own by setting the property (`$wpdb->thingmeta = 'wp_thingmeta'`),
/// so whether a type has a table is wpdb's state, not its naming rule.
pub trait MetaTables {
    /// `_get_meta_table( $type )`: the table's name, `None` where WordPress returns `false`.
    fn meta_table(&self, ty: &str) -> Option<String>;
}
