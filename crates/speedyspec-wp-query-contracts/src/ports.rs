//! The ports the query implementations call out through.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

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
    /// timezone (Not/AZone)`), its message holding the zone's bytes as they are. `text` and `timezone` are PHP
    /// strings as they are, bytes (they need not be UTF-8).
    fn parse(&self, text: &[u8], timezone: &[u8]) -> Result<Option<String>, QueryError>;
}

/// HTML escaping, as `WP_Date_Query::validate_date_values()` escapes each value it reports with `esc_html()`
/// (formatting.php L4800).
///
/// An implementation is `esc_html()` whole: the UTF-8 check against `blog_charset`, `_wp_specialchars()` with
/// its entity normalization, and the `esc_html` filter, which receives `text` as the caller passed it (an int
/// stays an int). The PHP adapter calls WordPress's own function.
pub trait Escaper {
    /// `esc_html( $text )`, bytes (on a site whose `blog_charset` is not UTF-8 it keeps bytes that are not UTF-8).
    /// [`QueryError::Thrown`] where PHP throws (`(string)` of an object without `__toString()`).
    fn esc_html(&self, text: &PhpValue) -> Result<Vec<u8>, QueryError>;
}

/// The notice channel: `_doing_it_wrong()`, which both query classes call for a malformed query.
pub trait Notices {
    /// `_doing_it_wrong( $function, $message, $version )`; `message` is bytes, as the escaped values in it are.
    fn doing_it_wrong(&self, function: &str, message: &[u8], version: &str);
}

/// The metadata tables `_get_meta_table()` (meta.php L1353) knows: `$wpdb->{$type}meta` when it is set.
///
/// wpdb sets the core meta tables (`postmeta`, `commentmeta`, `termmeta`, `usermeta`, and on multisite `blogmeta`
/// and `sitemeta`), and a plugin registers its own by setting the property (`$wpdb->thingmeta = 'wp_thingmeta'`),
/// so whether a type has a table is wpdb's state, not its naming rule.
pub trait MetaTables {
    /// `_get_meta_table( $type )`: `$wpdb->{$type}meta` as wpdb holds it (a string's bytes, or whatever value a
    /// plugin set that `empty()` does not reject), `None` where WordPress returns `false`. `ty` is bytes. The
    /// answer is stored in `$this->meta_table` as it is and interpolated into the SQL where WordPress interpolates it.
    fn meta_table(&self, ty: &[u8]) -> Option<PhpValue>;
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

/// The post objects `parse_query()` and `get_queried_object()` store, as PHP builds them (the posts seam).
pub trait PostObjects {
    /// `get_page_by_path( $path, OBJECT, $post_type )` (class-wp-query.php L1096, L1101). Neutral: null.
    fn page_by_path(&self, path: &PhpValue, post_type: &[u8]) -> Result<PhpValue, QueryError>;

    /// `get_post( $post )` (L4080). Neutral: null.
    fn get_post(&self, post: &PhpValue) -> Result<PhpValue, QueryError>;

    /// `get_post_type_object( $post_type )` (L1020, L4078). Neutral: null.
    fn post_type_object(&self, post_type: &PhpValue) -> Result<PhpValue, QueryError>;
}

/// The request around the query: `is_admin()` (load.php L1361), `wp_is_serving_rest_request()` (functions.php
/// L4949), `empty( $_GET[ $name ] )`, and `$GLOBALS['wp_the_query'] === $query`.
pub trait Request {
    /// `is_admin()` (class-wp-query.php L1052). Neutral: `false`.
    fn is_admin(&self) -> Result<bool, QueryError>;

    /// `wp_is_serving_rest_request()` (L1068). Neutral: `false`.
    fn is_serving_rest_request(&self) -> Result<bool, QueryError>;

    /// `empty( $_GET[ $name ] )` (L1463); `name` is bytes. Neutral: `true`.
    fn get_param_is_empty(&self, name: &[u8]) -> bool;

    /// `$GLOBALS['wp_the_query'] === $query`, `WP_Query::is_main_query()`'s body (L4877). Neutral: `false`.
    fn is_main_query(&self, query: &HookValue) -> bool;
}

/// The functions.php and formatting.php helpers `parse_query()` calls.
pub trait Formatting {
    /// `wp_parse_args( $args )` (class-wp-query.php L830), the `wp_parse_str` filter included for a string.
    /// Neutral: an array as it is, an object's `get_object_vars()`, anything else unchanged. A PHP adapter whose
    /// `wp_parse_args()` is not declared may still parse a string with `wp_parse_str()` when that is declared, as
    /// `wp_parse_args()` does; every SpeedySpec worker declares `wp_parse_str()` natively.
    fn parse_args(&self, args: &PhpValue) -> Result<PhpValue, QueryError>;

    /// `sanitize_title_for_query( $title )` (L1414), the `sanitize_title` filter included.
    ///
    /// `get_posts()` puts the answer between quotes in its SQL (`name`, `attachment` and `post_name__in`,
    /// L2195–2249), so the neutral answer fails closed. Neutral: `title` when it is already a fixed point of
    /// `sanitize_title_with_dashes( $title, '', 'query' )`, that is a string of at most 200 bytes matching
    /// `^(?:[a-z0-9_]|%[a-f0-9]{2})+(?:-(?:[a-z0-9_]|%[a-f0-9]{2})+)*$` (`utf8_uri_encode( $title, 200 )` cuts longer
    /// input, so a longer title is not a fixed point); otherwise `''`, `sanitize_title()`'s own answer for an empty
    /// result, a non-string included. WordPress's default filter gives the same answer for every fixed point, so the
    /// neutral differs from WordPress only for a title WordPress would rewrite, and it never yields a quote, a
    /// backslash or a space. Before 0.2.1 the neutral answer was `title` unchanged.
    fn sanitize_title_for_query(&self, title: &PhpValue) -> Result<PhpValue, QueryError>;

    /// `wp_basename( $path )` (L1228). Neutral: `path` unchanged.
    fn basename(&self, path: &PhpValue) -> Result<PhpValue, QueryError>;

    /// `call_user_func( function_exists( 'mb_strtolower' ) ? 'mb_strtolower' : 'strtolower', $term )` (L1580),
    /// bytes. Neutral: the ASCII bytes lowercased, the rest as they are.
    fn search_lowercase(&self, term: &[u8]) -> Result<Vec<u8>, QueryError>;
}

/// `_x( $text, $context )` (l10n.php), as `get_search_stopwords()` translates its list (class-wp-query.php L1627).
pub trait Translator {
    /// The `gettext_with_context` filter's answer as it gave it (a callback may answer a non-string).
    /// Neutral: `text` unchanged.
    fn translate_with_context(&self, text: &str, context: &str) -> Result<PhpValue, QueryError>;
}

/// What only PHP can do with a value holding objects.
pub trait ObjectValues {
    /// `$object->$name` where `isset()` holds; `Ok(None)` where it does not. `name` is bytes. A `__get()` or
    /// `__isset()` that throws is [`QueryError::Thrown`]. Neutral: `None`.
    fn property(&self, object: &PhpValue, name: &[u8]) -> Result<Option<PhpValue>, QueryError>;

    /// `$value instanceof $class`. Neutral: `false`.
    fn instance_of(&self, value: &PhpValue, class: &str) -> bool;

    /// `serialize( $value )`, for `query_vars_hash` (class-wp-query.php L1179); a `__serialize()` or `__sleep()`
    /// that throws is [`QueryError::Thrown`]. Neutral: `speedyspec_php_serialize::serialize()`'s bytes.
    fn serialize(&self, value: &PhpValue) -> Result<Vec<u8>, QueryError>;

    /// The `( $key, $item )` pairs `foreach ( $value as $key => $item )` visits in a live PHP object (the phase-1
    /// live marker), in PHP's order, from code outside the object's class: its public properties, declared then
    /// dynamic, keyed by name as `foreach` gives them (a numeric name stays the string, `"5"`, not an int). A `Traversable` object gives what
    /// its iterator yields instead, keys of any type; an iterator, `getIterator()` or property hook that throws is
    /// [`QueryError::Thrown`].
    ///
    /// The query rules walk plain values themselves; they ask this only for a live object, whose properties only
    /// PHP holds (`WP_Query::parse_search_terms()` over an override's `$terms`, L1590). Provided, so an
    /// implementation written before it still compiles. Neutral: no pairs, `Ok(vec![])`, what `foreach` visits in
    /// an object without public properties.
    fn public_properties(&self, value: &PhpValue) -> Result<Vec<(PhpValue, PhpValue)>, QueryError> {
        let _ = value;
        Ok(Vec::new())
    }

    /// `reset( $value )` of a live PHP object (the phase-1 live marker): the first entry of its property table,
    /// whatever its visibility (PHP 8.5 still takes an object, with a deprecation PHP only reports), and `false`
    /// for an object without properties.
    ///
    /// The query rules ask this only for a live object (`WP_Query::get_queried_object()`'s `reset(
    /// $query['terms'] )`, L4033). Provided, so an implementation written before it still compiles. Neutral:
    /// `false`, `reset()`'s answer for an object without properties.
    fn first_property(&self, value: &PhpValue) -> Result<PhpValue, QueryError> {
        let _ = value;
        Ok(PhpValue::Bool(false))
    }

    /// `(array) $value` of a live PHP object (the phase-1 live marker), as PHP's cast makes it: its property table,
    /// every visibility, in PHP's order, a private name as `"\0Class\0name"` and a protected one as `"\0*\0name"`
    /// (bytes), a numeric name as an int key; an `ArrayObject` or `ArrayIterator` gives its storage instead.
    ///
    /// The query rules ask this only for a live object: `WP_Query::parse_tax_query()`'s `(array)
    /// $query_vars['tag__in']` and the other ID and slug lists (L1306–L1424), and `parse_search()`'s `(array)` of the
    /// `post_search_columns` filter's answer (L1506). Provided, so an implementation written before it still
    /// compiles. Neutral: `array()`, the cast of an object without properties.
    fn array_cast(&self, value: &PhpValue) -> Result<PhpValue, QueryError> {
        let _ = value;
        Ok(PhpValue::Array(Vec::new()))
    }
}
