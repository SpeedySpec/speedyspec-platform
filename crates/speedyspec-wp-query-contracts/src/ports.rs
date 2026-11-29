//! The ports the query implementations call out through.

use speedyspec_php_serialize::PhpValue;

use crate::QueryError;

/// Date parsing, as `WP_Date_Query::build_mysql_datetime()` uses PHP's `date_create()` (class-wp-date-query.php L896).
///
/// The date query also asks it for `"now"`: in the site's time zone for `current_time( 'Y' )` (functions.php L82),
/// and in `UTC` for the current year `mktime()` assumes when it is given a null year (PHP's default time zone, which
/// WordPress sets to UTC). An implementation answers from the request's clock.
pub trait DateParser {
    /// `date_create( $text, new DateTimeZone( $tz ) )` formatted `Y-m-d H:i:s` in that zone; `Ok(None)` when PHP's
    /// parser fails. A zone `new DateTimeZone()` rejects is the exception it throws, as
    /// [`QueryError::Thrown`] (`DateInvalidTimeZoneException`, `DateTimeZone::__construct(): Unknown or bad
    /// timezone (Not/AZone)`). `text` is the PHP string as it is, bytes (it need not be UTF-8).
    fn parse(&self, text: &[u8], timezone: &str) -> Result<Option<String>, QueryError>;
}

/// HTML escaping, as `WP_Date_Query::validate_date_values()` escapes each value it reports with `esc_html()`
/// (formatting.php L4800).
///
/// An implementation is `esc_html()` whole: the UTF-8 check against `blog_charset`, `_wp_specialchars()` with
/// its entity normalization, and the `esc_html` filter, which receives `text` as the caller passed it (an int
/// stays an int). The PHP adapter calls WordPress's own function.
pub trait Escaper {
    /// `esc_html( $text )`. [`QueryError::Thrown`] where PHP throws (`(string)` of an object without
    /// `__toString()`).
    fn esc_html(&self, text: &PhpValue) -> Result<String, QueryError>;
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
    /// `_get_meta_table( $type )`: the table's name, `None` where WordPress returns `false`. Both are PHP strings,
    /// bytes: the name is interpolated into the SQL as it is.
    fn meta_table(&self, ty: &[u8]) -> Option<Vec<u8>>;
}

/// PHP's string conversion of an object, as WordPress's string interpolation, `implode()` and the `string`
/// parameters of PHP's internal functions (`trim()`, `strtoupper()`, `str_contains()`, `preg_match()`…) make it:
/// the object's `__toString()` (a `Stringable` object).
///
/// The query rules build SQL text from values a plugin may set to objects (a meta key, a property, an override's
/// answer); only PHP can run `__toString()`, so they ask this port for every object they convert. An object without
/// `__toString()` (an enum included) is not an error here: the caller raises the error PHP raises at its own call
/// site, the internal function's `TypeError` (`trim(): Argument #1 ($string) must be of type string, Foo given`) or
/// the cast `Error` of interpolation (`Object of class Foo could not be converted to string`).
pub trait ObjectStrings {
    /// `(string) $object`: `Ok(Some(bytes))` for a `Stringable` object, `Ok(None)` for one without `__toString()`
    /// (nothing thrown), and [`QueryError::Thrown`] when `__toString()` itself throws.
    fn to_string(&self, object: &PhpValue) -> Result<Option<Vec<u8>>, QueryError>;
}
