//! The ports the query implementations call out through.

use speedyspec_php_serialize::semantics::{to_array_key, to_php_string};
use speedyspec_php_serialize::{PhpKey, PhpValue};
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

/// The notice channel: `_doing_it_wrong()`, which both query classes call for a malformed query, and the
/// deprecation notices `get_posts()` and the lazy-load methods raise.
pub trait Notices {
    /// `_doing_it_wrong( $function, $message, $version )`; `message` is bytes, as the escaped values in it are.
    fn doing_it_wrong(&self, function: &str, message: &[u8], version: &str);

    /// `_deprecated_argument( $function, $version, $message )`, as `get_posts()` raises it for `caller_get_posts`
    /// (class-wp-query.php L1987); `message` is bytes, the translated text as `__()` gave it. Fallible: the
    /// `deprecated_argument_run` action fires. Provided, so an implementation written before it still compiles.
    /// Neutral: nothing.
    fn query_deprecated_argument(
        &self,
        function: &str,
        version: &str,
        message: &[u8],
    ) -> Result<(), QueryError> {
        let _ = (function, version, message);
        Ok(())
    }

    /// `_deprecated_function( $function, $version, $replacement )`, as `lazyload_term_meta()` and
    /// `lazyload_comment_meta()` raise it (L5173, L5188); `replacement` is bytes. Fallible: the
    /// `deprecated_function_run` action fires. Provided, so an implementation written before it still compiles.
    /// Neutral: nothing.
    fn query_deprecated_function(
        &self,
        function: &str,
        version: &str,
        replacement: &[u8],
    ) -> Result<(), QueryError> {
        let _ = (function, version, replacement);
        Ok(())
    }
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

    /// `array_map( 'get_post', $posts )` (L3335, L3476, L3673): the `WP_Post` objects as PHP builds them, one per
    /// entry, in order (posts-contracts' `Posts::get` answers the raw row instead). Provided, so an
    /// implementation written before it still compiles. Neutral: [`PostObjects::get_post`] of each entry.
    fn posts_from(&self, posts: &[PhpValue]) -> Result<Vec<PhpValue>, QueryError> {
        posts.iter().map(|post| self.get_post(post)).collect()
    }

    /// `get_post_status( $post )` (L3507), given the object as `get_posts()` holds it (a `posts_pre_query` answer
    /// need not be in the table): the `get_post_status` filter's answer, untouched (posts-contracts'
    /// `Posts::status` takes an id and answers a typed name). Provided, so an implementation written before it
    /// still compiles. Neutral: `false`.
    fn post_status(&self, post: &PhpValue) -> Result<PhpValue, QueryError> {
        let _ = post;
        Ok(PhpValue::Bool(false))
    }

    /// `_prime_post_caches( $ids, $update_term_cache, $update_meta_cache )` (L3333, L3463, L3680). The ids are passed
    /// as PHP holds them, because `_validate_cache_id()` raises `_doing_it_wrong` for one that is not an integer
    /// (posts-contracts' `Posts::prime_caches` takes `PostId`s); both flags are only tested for truth. Provided, so
    /// an implementation written before it still compiles. Neutral: nothing.
    fn prime_post_caches(
        &self,
        ids: &[PhpValue],
        terms: bool,
        meta: bool,
    ) -> Result<(), QueryError> {
        let _ = (ids, terms, meta);
        Ok(())
    }

    /// `_prime_post_parent_id_caches( $ids )` (L3308), the ids as PHP holds them for the same `_validate_cache_id()`
    /// reason. Provided, so an implementation written before it still compiles. Neutral: nothing.
    fn prime_parent_id_caches(&self, ids: &[PhpValue]) -> Result<(), QueryError> {
        let _ = ids;
        Ok(())
    }

    /// `update_post_caches( $posts, $post_type, $update_term_cache, $update_meta_cache )` (L3677), which no posts
    /// contract carries (`Posts::update_cache` is `update_post_cache()`). Provided, so an implementation written
    /// before it still compiles. Neutral: nothing.
    fn update_post_caches(
        &self,
        posts: &PhpValue,
        post_type: &PhpValue,
        terms: bool,
        meta: bool,
    ) -> Result<(), QueryError> {
        let _ = (posts, post_type, terms, meta);
        Ok(())
    }

    /// `wp_queue_posts_for_term_meta_lazyload( $posts )` (L3696), which no contract carries. Provided, so an
    /// implementation written before it still compiles. Neutral: nothing.
    fn queue_term_meta_lazyload(&self, posts: &PhpValue) -> Result<(), QueryError> {
        let _ = posts;
        Ok(())
    }

    /// `update_post_author_caches( $posts )` (post.php L8288), as `the_post()` primes the authors before the loop
    /// (class-wp-query.php L3821); `posts` as `the_post()` holds them. Provided, so an implementation written before
    /// it still compiles. Neutral: nothing.
    fn update_post_author_caches(&self, posts: &PhpValue) -> Result<(), QueryError> {
        let _ = posts;
        Ok(())
    }

    /// `get_page_children( $page_id, $pages )` (post.php L6608), as `get_pages()` walks `child_of` (L6919, L6925):
    /// the descendants as it answers them, both arguments as PHP holds them. Provided, so an implementation written
    /// before it still compiles. Neutral: `array()`.
    fn page_children(&self, page_id: &PhpValue, pages: &PhpValue) -> Result<PhpValue, QueryError> {
        let _ = (page_id, pages);
        Ok(PhpValue::Array(Vec::new()))
    }

    /// `update_post_cache( $posts )` (post.php L8152), as `get_children()` caches its children (L1040); `posts` as
    /// PHP holds them (posts-contracts' `Posts::update_cache` takes typed rows). Provided, so an implementation
    /// written before it still compiles. Neutral: nothing.
    fn update_post_cache(&self, posts: &PhpValue) -> Result<(), QueryError> {
        let _ = posts;
        Ok(())
    }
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

    /// `wp_using_ext_object_cache()` (load.php), as `get_posts()` decides whether to split the query (L3404). The
    /// object-cache contract's `is_persistent` does not see the PHP global `wp_using_ext_object_cache( true )`
    /// sets. Provided, so an implementation written before it still compiles. Neutral: `false`.
    fn using_ext_object_cache(&self) -> Result<bool, QueryError> {
        Ok(false)
    }

    /// `$_SERVER['REQUEST_METHOD']` where it is set and a string, its bytes as they are; `None` otherwise. The
    /// random-content check upper-cases it itself (query.php L1318). It runs no PHP. Provided, so an implementation
    /// written before it still compiles. Neutral: `None`, a request without a method (the CLI).
    fn request_method(&self) -> Option<Vec<u8>> {
        None
    }

    /// `get_default_feed()` (feed.php L80), as `is_feed()` reads the `feed` var `'feed'` (class-wp-query.php L4495):
    /// the `default_feed` filter's answer as it gave it. Fallible: the filter runs PHP. Provided, so an
    /// implementation written before it still compiles. Neutral: `'rss2'`.
    fn default_feed(&self) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Str(b"rss2".to_vec()))
    }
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

    /// `count( $value )` of a live PHP object (the phase-1 live marker): `Some` with what its `count()` answers
    /// where it is `Countable` (an `ArrayObject` its storage's length), `None` where it is not, so the caller raises
    /// the `TypeError` PHP raises at its own call site. A `count()` that throws is [`QueryError::Thrown`].
    ///
    /// The query rules ask this only for a live object, which a filter answering `$this->posts` may give:
    /// `get_posts()`'s `$this->post_count = count( $this->posts );` after `the_posts` (class-wp-query.php L3670),
    /// and the counts of the `id=>parent` mode and of the sticky posts (L3365, L3606). Provided, so an implementation
    /// written before it still compiles. Neutral: `None`, PHP's answer for an object that is not `Countable`.
    fn count_of(&self, value: &PhpValue) -> Result<Option<i64>, QueryError> {
        let _ = value;
        Ok(None)
    }

    /// `$object->$name = $value`, in place, as `get_posts()` writes the `id=>parent` rows' `ID` and `post_parent`
    /// (L3374–3375); `name` is bytes.
    ///
    /// Provided, so an implementation written before it still compiles. The default writes a plain
    /// [`PhpValue::Object`]'s property in place (replacing it where it is set, else appending it); fails with PHP's
    /// `Error` (`Attempt to assign property "ID" on null`) as [`QueryError::Thrown`] for null, a scalar or an array;
    /// and fails with [`QueryError::Type`] for a live object (the phase-1 marker) or any other value only PHP holds,
    /// whose properties only the PHP adapter can write.
    fn set_property(
        &self,
        object: &mut PhpValue,
        name: &[u8],
        value: PhpValue,
    ) -> Result<(), QueryError> {
        match object {
            PhpValue::Object { properties, .. } => {
                match properties
                    .iter_mut()
                    .find(|(k, _)| matches!(k, PhpKey::Str(key) if key.as_slice() == name))
                {
                    Some(slot) => slot.1 = value,
                    None => properties.push((PhpKey::Str(name.to_vec()), value)),
                }
                Ok(())
            }
            PhpValue::Null
            | PhpValue::Bool(_)
            | PhpValue::Int(_)
            | PhpValue::Float(_)
            | PhpValue::Str(_)
            | PhpValue::Array(_) => Err(QueryError::Thrown {
                class: "Error".into(),
                message: format!(
                    "Attempt to assign property \"{}\" on {}",
                    String::from_utf8_lossy(name),
                    php_type_name(object)
                ),
            }),
            _ => Err(QueryError::Type(format!(
                "property \"{}\" of a live object can only be written by PHP",
                String::from_utf8_lossy(name)
            ))),
        }
    }

    /// `$object[ $key ]`, a read, as PHP gives it; `key` as the caller holds it.
    ///
    /// The query rules read plain arrays themselves; they ask this for a live `ArrayAccess` object (the phase-1
    /// marker), whose `offsetGet()` only PHP can run: the query vars and `$this->posts` a filter answered with one.
    /// Provided, so an implementation written before it still compiles. The default:
    /// - an array: the entry at `key` made an array key as PHP makes it (an integer-like string is the int, a float
    ///   truncated, a bool `0` or `1`, null `""`), or null where there is none (PHP warns); an array, object or enum
    ///   key is PHP's `TypeError` as [`QueryError::Type`] (`Cannot access offset of type array on array`);
    /// - null, a bool, an int or a float: null (PHP warns);
    /// - a string: the one byte at the offset, counted from the end when negative (`"abc"[0]` is `"a"`,
    ///   `"abc"[-1]` is `"c"`), or `""` outside the string (PHP warns `Uninitialized string offset`). The offset is an
    ///   int, a float truncated, a bool or null as `0` or `1` (PHP warns `String offset cast occurred`), or a numeric
    ///   string holding an integer, whitespace and sign allowed (`" 1"`, `"-1"`, `"01"`); a string with an integer
    ///   prefix (`"1x"`) uses the prefix (PHP warns `Illegal string offset`). Any other string (`"x"`, `"1.5"`,
    ///   `"1e0"`, one out of the int range) is PHP's `TypeError` as [`QueryError::Type`] (`Cannot access offset of
    ///   type string on string`), and so is an array, object or enum key (`… of type array on string`);
    /// - a plain [`PhpValue::Object`]: PHP's `Error` as [`QueryError::Thrown`] (`Cannot use object of type stdClass
    ///   as array`). A plain value is taken to implement no `ArrayAccess`, since an `ArrayAccess` object crosses as a
    ///   live marker;
    /// - a live object or any other value only PHP holds: [`QueryError::Type`].
    ///
    /// The string answers are PHP 8.5's, checked against its CLI.
    fn offset_get(&self, object: &PhpValue, key: &PhpValue) -> Result<PhpValue, QueryError> {
        match object {
            PhpValue::Array(items) => {
                let key = array_offset(key, "on array")?;
                Ok(items
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| v.clone())
                    .unwrap_or(PhpValue::Null))
            }
            PhpValue::Null | PhpValue::Bool(_) | PhpValue::Int(_) | PhpValue::Float(_) => {
                Ok(PhpValue::Null)
            }
            PhpValue::Str(text) => {
                let offset = match string_offset(key) {
                    StringOffset::Exact(n) | StringOffset::Prefix(n) => n,
                    StringOffset::Invalid(ty) => return Err(string_offset_error(&ty)),
                };
                Ok(PhpValue::Str(
                    within(offset, text.len())
                        .filter(|&at| at < text.len())
                        .map(|at| vec![text[at]])
                        .unwrap_or_default(),
                ))
            }
            _ => Err(offset_unsupported(object)),
        }
    }

    /// `isset( $object[ $key ] )`, as PHP answers it; `key` as the caller holds it. Asked for a live `ArrayAccess`
    /// object, as [`ObjectValues::offset_get`] is, whose `offsetExists()` only PHP can run. Provided, so an
    /// implementation written before it still compiles. The default:
    /// - an array: whether the entry at `key` (made an array key as PHP makes it) is set and not null; an array,
    ///   object or enum key is PHP's `TypeError` (`Cannot access offset of type array in isset or empty`);
    /// - null, a bool, an int or a float: `false`;
    /// - a string: whether the offset is inside the string, the offset made as [`ObjectValues::offset_get`] makes
    ///   it, except that only a whole integer string counts (`isset( "abc"["1x"] )` is `false`) and any key PHP
    ///   rejects is `false`, not an error;
    /// - a plain [`PhpValue::Object`]: PHP's `Error` (`Cannot use object of type stdClass as array`);
    /// - a live object or any other value only PHP holds: [`QueryError::Type`].
    fn offset_exists(&self, object: &PhpValue, key: &PhpValue) -> Result<bool, QueryError> {
        match object {
            PhpValue::Array(items) => {
                let key = array_offset(key, "in isset or empty")?;
                Ok(items
                    .iter()
                    .any(|(k, v)| *k == key && !matches!(v, PhpValue::Null)))
            }
            PhpValue::Null | PhpValue::Bool(_) | PhpValue::Int(_) | PhpValue::Float(_) => Ok(false),
            PhpValue::Str(text) => Ok(match string_offset(key) {
                StringOffset::Exact(n) => within(n, text.len()).is_some_and(|at| at < text.len()),
                StringOffset::Prefix(_) | StringOffset::Invalid(_) => false,
            }),
            _ => Err(offset_unsupported(object)),
        }
    }

    /// `$object[ $key ] = $value`, in place; `key` as the caller holds it. Asked for a live `ArrayAccess` object, as
    /// [`ObjectValues::offset_get`] is, whose `offsetSet()` only PHP can run. Provided, so an implementation written
    /// before it still compiles. The default:
    /// - an array: the entry at `key` (made an array key as PHP makes it) replaced where it is set, else appended;
    ///   an array, object or enum key is PHP's `TypeError` (`Cannot access offset of type array on array`);
    /// - null, or `false` (PHP deprecates that): it becomes the array holding the one entry;
    /// - `true`, an int or a float: PHP's `Error` (`Cannot use a scalar value as an array`);
    /// - a string: the byte at the offset (made as [`ObjectValues::offset_get`] makes it, with the same
    ///   `TypeError`s) replaced by the first byte of `(string) $value` (PHP warns when there are more). An offset
    ///   past the end pads the string with spaces first; a negative one before the start leaves it unchanged (PHP
    ///   warns `Illegal string offset`). A value whose string is empty (`''`, `false`, null) is PHP's `Error`
    ///   (`Cannot assign an empty string to a string offset`), and a plain object or enum value PHP's `Error`
    ///   (`Object of class stdClass could not be converted to string`); a live object value is
    ///   [`QueryError::Type`], since only PHP can run its `__toString()`. A pad past 2^31 bytes, which PHP's memory
    ///   limit refuses, is [`QueryError::Type`] rather than an allocation;
    /// - a plain [`PhpValue::Object`]: PHP's `Error` (`Cannot use object of type stdClass as array`);
    /// - a live object or any other value only PHP holds: [`QueryError::Type`].
    fn offset_set(
        &self,
        object: &mut PhpValue,
        key: &PhpValue,
        value: PhpValue,
    ) -> Result<(), QueryError> {
        match object {
            PhpValue::Array(items) => {
                let key = array_offset(key, "on array")?;
                match items.iter_mut().find(|(k, _)| *k == key) {
                    Some(slot) => slot.1 = value,
                    None => items.push((key, value)),
                }
                Ok(())
            }
            PhpValue::Null | PhpValue::Bool(false) => {
                let key = array_offset(key, "on array")?;
                *object = PhpValue::Array(vec![(key, value)]);
                Ok(())
            }
            PhpValue::Bool(true) | PhpValue::Int(_) | PhpValue::Float(_) => {
                Err(QueryError::Thrown {
                    class: "Error".into(),
                    message: "Cannot use a scalar value as an array".into(),
                })
            }
            PhpValue::Str(text) => {
                let offset = match string_offset(key) {
                    StringOffset::Exact(n) | StringOffset::Prefix(n) => n,
                    StringOffset::Invalid(ty) => return Err(string_offset_error(&ty)),
                };
                let Some(at) = within(offset, text.len()) else {
                    return Ok(());
                };
                let byte = match &value {
                    PhpValue::Object { class, .. } | PhpValue::Enum { class, .. } => {
                        return Err(QueryError::Thrown {
                            class: "Error".into(),
                            message: format!(
                                "Object of class {class} could not be converted to string"
                            ),
                        });
                    }
                    PhpValue::Custom { .. } | PhpValue::Ref(_) | PhpValue::ObjectRef(_) => {
                        return Err(QueryError::Type(
                            "a live object's string can only be made by PHP".into(),
                        ));
                    }
                    other => to_php_string(other).first().copied(),
                };
                let Some(byte) = byte else {
                    return Err(QueryError::Thrown {
                        class: "Error".into(),
                        message: "Cannot assign an empty string to a string offset".into(),
                    });
                };
                if at >= text.len() {
                    if at >= STRING_OFFSET_PAD_LIMIT {
                        return Err(QueryError::Type(format!(
                            "string offset {at} needs more memory than PHP allows"
                        )));
                    }
                    text.resize(at, b' ');
                    text.push(byte);
                } else {
                    text[at] = byte;
                }
                Ok(())
            }
            _ => Err(offset_unsupported(object)),
        }
    }
}

/// `key` made an array key as PHP makes it, or PHP's `TypeError` for a key no array takes (`place` ends its
/// message: `on array`, or `in isset or empty`).
fn array_offset(key: &PhpValue, place: &str) -> Result<PhpKey, QueryError> {
    to_array_key(key).ok_or_else(|| {
        let ty = match key {
            PhpValue::Object { class, .. }
            | PhpValue::Custom { class, .. }
            | PhpValue::Enum { class, .. } => class.as_str(),
            _ => "array",
        };
        QueryError::Type(format!("Cannot access offset of type {ty} {place}"))
    })
}

/// Why the default offset operations cannot address `value`: PHP's `Error` for a plain object, which implements
/// no `ArrayAccess` as far as a plain value knows, and [`QueryError::Type`] for a live object or anything else only
/// PHP holds.
fn offset_unsupported(value: &PhpValue) -> QueryError {
    match value {
        PhpValue::Object { class, .. } => QueryError::Thrown {
            class: "Error".into(),
            message: format!("Cannot use object of type {class} as array"),
        },
        _ => QueryError::Type("a live object's offsets can only be addressed by PHP".into()),
    }
}

/// The largest string a default string-offset write pads to: 2^31 bytes, past PHP's default 128M memory limit.
const STRING_OFFSET_PAD_LIMIT: usize = 1 << 31;

/// A string offset's key as PHP 8.5 reads it (`zend_check_dimension_interned()` over `is_numeric_string_ex()`).
enum StringOffset {
    /// An int, a float truncated, a bool or null as `0` or `1`, or a whole integer string.
    Exact(i64),
    /// A string with an integer prefix and something else after it (`"1x"`): the prefix, with PHP's warning.
    Prefix(i64),
    /// A key PHP refuses with a `TypeError`, by the type name its message gives.
    Invalid(String),
}

/// `key` as a string offset.
fn string_offset(key: &PhpValue) -> StringOffset {
    match key {
        PhpValue::Int(n) => StringOffset::Exact(*n),
        PhpValue::Bool(b) => StringOffset::Exact(i64::from(*b)),
        PhpValue::Null => StringOffset::Exact(0),
        PhpValue::Float(_) => match to_array_key(key) {
            Some(PhpKey::Int(n)) => StringOffset::Exact(n),
            _ => StringOffset::Exact(0),
        },
        PhpValue::Str(text) => integer_string(text),
        PhpValue::Object { class, .. }
        | PhpValue::Custom { class, .. }
        | PhpValue::Enum { class, .. } => StringOffset::Invalid(class.clone()),
        _ => StringOffset::Invalid("array".into()),
    }
}

/// A string key read as `is_numeric_string_ex()` reads it, errors allowed: leading whitespace, a sign and digits
/// make an integer, whole when only whitespace follows, a prefix when anything else does. A fraction, an exponent,
/// an int out of range or no digits make it a float or not numeric: PHP's `TypeError`.
fn integer_string(text: &[u8]) -> StringOffset {
    const SPACE: &[u8] = b" \t\n\r\x0b\x0c";
    let invalid = || StringOffset::Invalid("string".into());
    let mut at = text.iter().take_while(|b| SPACE.contains(b)).count();
    let negative = text.get(at) == Some(&b'-');
    if matches!(text.get(at), Some(b'+' | b'-')) {
        at += 1;
    }
    let digits = text[at..].iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return invalid();
    }
    let number = &text[at..at + digits];
    at += digits;
    match text.get(at) {
        Some(b'.') => return invalid(),
        Some(b'e' | b'E') => {
            let mut exponent = at + 1;
            if matches!(text.get(exponent), Some(b'+' | b'-')) {
                exponent += 1;
            }
            if text.get(exponent).is_some_and(u8::is_ascii_digit) {
                return invalid();
            }
        }
        _ => {}
    }
    let significant: &[u8] = {
        let zeros = number.iter().take_while(|&&b| b == b'0').count();
        &number[zeros..]
    };
    if significant.len() > 19 {
        return invalid();
    }
    let magnitude = significant
        .iter()
        .fold(0i128, |n, b| n * 10 + i128::from(b - b'0'));
    let Ok(value) = i64::try_from(if negative { -magnitude } else { magnitude }) else {
        return invalid();
    };
    if text[at..].iter().all(|b| SPACE.contains(b)) {
        StringOffset::Exact(value)
    } else {
        StringOffset::Prefix(value)
    }
}

/// PHP's `TypeError` for a string offset of type `ty`.
fn string_offset_error(ty: &str) -> QueryError {
    QueryError::Type(format!("Cannot access offset of type {ty} on string"))
}

/// `offset` counted from the start of a string `len` bytes long (a negative one from its end), or `None` before
/// its start.
fn within(offset: i64, len: usize) -> Option<usize> {
    let len = i64::try_from(len).ok()?;
    let from_start = if offset < 0 {
        offset.checked_add(len)?
    } else {
        offset
    };
    usize::try_from(from_start).ok()
}

/// A null, scalar or array as PHP's engine errors name it (`zend_zval_value_name()`: `true` and `false` by value).
fn php_type_name(value: &PhpValue) -> &'static str {
    match value {
        PhpValue::Null => "null",
        PhpValue::Bool(true) => "true",
        PhpValue::Bool(false) => "false",
        PhpValue::Int(_) => "int",
        PhpValue::Float(_) => "float",
        PhpValue::Str(_) => "string",
        _ => "array",
    }
}

/// `wp_post_mime_type_where( $post_mime_types, $table_alias )` (post.php L3953), which no contract carries (the
/// posts seam's), as `get_posts()` builds its MIME type clause (class-wp-query.php L2494). The post types and
/// statuses `get_posts()` reads come from posts-contracts' `PostTypes` and `PostStatuses` instead.
pub trait PostMimeTypes {
    /// The `AND (…)` clause, bytes; `types` is the query var as PHP holds it and `table_alias` the posts table.
    /// Neutral: `''`.
    fn mime_type_where(&self, types: &PhpValue, table_alias: &[u8]) -> Result<Vec<u8>, QueryError>;
}

/// The wpdb text helpers the wpdb contract doesn't carry.
pub trait SqlText {
    /// `$wpdb->placeholder_escape()` (class-wp-query.php L5119), bytes; it runs no PHP. Neutral: none (an empty
    /// string).
    ///
    /// With the empty neutral, `generate_cache_key()`'s `str_contains( $value, $placeholder )` (L5131) is true for
    /// every string leaf, as PHP 8's `str_contains()` is for `''`, so it calls
    /// [`SqlText::remove_placeholder_escape`] on each of them. The contract expects an implementation to keep those
    /// calls (not to skip them for an empty escape): the neutral `remove_placeholder_escape` is the identity, so the
    /// key is unchanged, and an adapter that pairs an empty escape with another removal still sees every leaf.
    fn placeholder_escape(&self) -> Vec<u8>;

    /// `$wpdb->remove_placeholder_escape( $text )` (L5132, L5140), bytes. Neutral: `text` unchanged.
    fn remove_placeholder_escape(&self, text: &[u8]) -> Result<Vec<u8>, QueryError>;

    /// `esc_sql( $data )` (L2632, L2637), arrays included: `$wpdb->_escape()`, which escapes each leaf with
    /// `_real_escape()` and keeps the keys. Neutral: what RC2's `_real_escape()` gives without a connection, leaf by
    /// leaf: `''` for a leaf that is not scalar (null, an object), else `addslashes()` of its string form (`true` is
    /// `1`, `false` is `''`), then `add_placeholder_escape()`, which is the identity while the neutral
    /// [`SqlText::placeholder_escape`] is empty.
    fn esc_sql(&self, data: &PhpValue) -> Result<PhpValue, QueryError>;
}

/// `microtime()`, the query cache's `last_changed` value (`wp_cache_get_last_changed()`, L3281), which
/// posts-contracts' `Clock` lacks. `current_time( 'mysql' )` (L3531) comes from that `Clock`'s `now_local`.
pub trait QueryClock {
    /// `microtime()`'s string, `"0.12345600 1764460800"`: the fraction of the second to eight places, a space, then
    /// the Unix seconds. It runs no PHP. Neutral: the system clock in PHP's format.
    fn microtime(&self) -> Vec<u8>;
}

/// plugin.php's registry calls the hooks contract lacks.
pub trait HookRegistry {
    /// `remove_all_filters( $hook )` (plugin.php; class-wp-query.php L1960), `hook` bytes. Neutral: nothing.
    fn remove_all_filters(&self, hook: &[u8]) -> Result<(), QueryError>;

    /// `current_filter()` (plugin.php L374): the hook running now, `end( $wp_current_filter )`, as PHP holds it (a
    /// string, or `false` when none runs). `is_main_query()` asks it inside `pre_get_posts` (query.php L955). It
    /// runs no PHP. Named apart from the hooks contract's methods. Provided, so an implementation written before it
    /// still compiles. Neutral: `false`.
    fn query_current_filter(&self) -> PhpValue {
        PhpValue::Bool(false)
    }

    /// `current_action()` (plugin.php L662), the same as [`HookRegistry::query_current_filter`], as
    /// `wp_random_content_flush_rewrite_rules_for_post()` reads it (query.php L1899). Provided, so an implementation
    /// written before it still compiles. Neutral: `false`.
    fn query_current_action(&self) -> PhpValue {
        PhpValue::Bool(false)
    }
}

/// The PHP globals the loop and query.php read and write: `$post`, `$id`, `$authordata`, `$currentday`,
/// `$currentmonth`, `$page`, `$pages`, `$multipage`, `$more`, `$numpages`, `$comment`, `$wp_query` and
/// `$wp_the_query`, by name without the `$`.
///
/// They stay PHP globals: a PHP adapter reads and writes `$GLOBALS`, so a theme sees each write as WordPress makes
/// it. A live object (the phase-1 marker) is held as the PHP adapter gives it. Fallible: a `$GLOBALS` write can
/// run a destructor. Neutral: an in-memory map, every name unset to begin with.
pub trait Globals {
    /// `$GLOBALS[ $name ]`: `None` where it is not set. Neutral: the map's entry. Named apart from
    /// [`QueryParser::get`](crate::QueryParser::get), which a `$wp_query` proxy may implement beside it.
    fn read_global(&self, name: &str) -> Result<Option<PhpValue>, QueryError>;

    /// `$GLOBALS[ $name ] = $value`. Neutral: the map's entry replaced.
    fn write_global(&self, name: &str, value: PhpValue) -> Result<(), QueryError>;

    /// `unset( $GLOBALS[ $name ] )`. Neutral: the map's entry removed.
    fn unset_global(&self, name: &str) -> Result<(), QueryError>;
}

/// `$wp_rewrite`'s methods and `flush_rewrite_rules()` (the route seam's, not ported yet), as
/// `wp_random_content_flush_rewrite_rules_for_post()` reads them (query.php L1916–1928). Neutral: a site without
/// permalinks.
pub trait RewriteRules {
    /// `$wp_rewrite->using_permalinks()` (class-wp-rewrite.php L365). Neutral: `false`.
    fn using_permalinks(&self) -> Result<bool, QueryError>;

    /// `$wp_rewrite->get_random_base()` (L2223), bytes. Neutral: `''`.
    fn random_base(&self) -> Result<Vec<u8>, QueryError>;

    /// `$wp_rewrite->post_permalinks_share_random_base()` (L2260). Neutral: `false`.
    fn post_permalinks_share_random_base(&self) -> Result<bool, QueryError>;

    /// `flush_rewrite_rules( $hard )` (rewrite.php L282). Neutral: nothing.
    fn flush_rewrite_rules(&self, hard: bool) -> Result<(), QueryError>;
}

/// The response headers `wp_random_content_redirect()` sends (query.php L1834–1837). Neutral: a response whose
/// headers have gone, so nothing is sent.
pub trait Responses {
    /// `nocache_headers()` (functions.php L1573), its `nocache_headers` filter included. Neutral: nothing.
    fn nocache_headers(&self) -> Result<(), QueryError>;

    /// `headers_sent()`. It runs no PHP. Neutral: `true`.
    fn headers_sent(&self) -> bool;

    /// `header( $line )`, `line` bytes. Neutral: nothing.
    fn header(&self, line: &[u8]) -> Result<(), QueryError>;
}

/// The random numbers the random-content functions draw: `wp_rand()` (pluggable.php L3020, a plugin may replace
/// it) for the sample ids (query.php L1468), and PHP's `shuffle()` for the pool (L1667).
///
/// Neutral: deterministic, so two runs agree: a seeded xorshift for `random_between()`, and a Fisher-Yates shuffle drawing
/// from the same generator.
pub trait Random {
    /// `wp_rand( $min, $max )`: an int in `min..=max`. Fallible: a pluggable `wp_rand()` runs PHP. Neutral: the
    /// seeded xorshift's next draw in that range. Named apart from the text and password contracts' `rand()`.
    fn random_between(&self, min: i64, max: i64) -> Result<i64, QueryError>;

    /// `shuffle( $values )`: the same values, reordered (keys renumbered, as `shuffle()` does). It runs no PHP.
    /// Neutral: a Fisher-Yates shuffle over the seeded xorshift.
    fn shuffle(&self, values: Vec<PhpValue>) -> Vec<PhpValue>;
}
