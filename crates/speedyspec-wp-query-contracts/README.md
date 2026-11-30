# speedyspec-wp-query-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-query-contracts.svg)](https://crates.io/crates/speedyspec-wp-query-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-query-contracts/badge.svg)](https://docs.rs/speedyspec-wp-query-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's query classes contracts: the meta query, date query and `WP_Query` parse states, `WP_Query`'s run side,
its loop and conditionals, their ports and errors.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`query`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/query).

## What it gives you

- `MetaQueryState` and `ClauseSql`, plus `MetaQueries`: `WP_Meta_Query` as a plain state and the operations over it.
- `DateQueryState`, plus `DateQueries`: `WP_Date_Query` the same way.
- `DateParser` (PHP's `date_create()`), `Escaper` (`esc_html()`) and `Notices` (`_doing_it_wrong()`), the ports the date query leans on.
- `MetaTables` (`_get_meta_table()`), the port the meta query reads its tables through.
- `ObjectStrings` (`(string) $object`, an object's `__toString()`), the port both queries convert an object through
  where WordPress interpolates it or passes it to a `string` parameter.
- SQL text as bytes (`ClauseSql`, `build_time_query()`, the `get_sql()` arguments, clause keys and compares), as
  PHP's strings are: a value that is not UTF-8 reaches the SQL unchanged. Dates, time zones, escaped HTML and
  `_doing_it_wrong()` messages are bytes too.
- `QueryState`, `QueryFlags` and `QueryParser`: `WP_Query`'s parse side (see "Parsing the query" below).
- `QueryRunner` and `Clauses`: `WP_Query`'s run side (see "Running the query" below).
- `QueryLoop`, `PostData` and `QueryConditionals`: `WP_Query`'s loop, postdata and the conditionals that take
  arguments (see "The loop and the conditionals" below).
- `META_QUERIES`, `DATE_QUERIES`, `QUERY_PARSER`, `QUERY_RUNNER`, `QUERY_LOOP` and `QUERY_CONDITIONALS`, the
  container keys the implementations bind under; `TAX_QUERY`, `TERMS` and `USERS`, the keys the taxonomy port binds
  its own implementations under; `COMMENTS`, the key a comments port binds its own `Comments` under; and `LINKS`,
  the key the link-template port binds its own `Links` under.
- `QueryError`, and a `conformance` suite for `MetaQueries`, for `DateQueries`, for `QueryParser`, for
  `QueryRunner` and for `QueryLoop` with `QueryConditionals`.

## Parsing the query

`QueryState` holds every `WP_Query` property, public, protected and private, as the object holds it: each is a
`Slot`, a `PhpValue`, or `None` for a property `unset()` has removed (`init()` unsets eight, so a second
`parse_query()` sees `! isset( $this->query )`). Its 31 `is_*` flags are a `QueryFlags`; the typed `bool`
properties `is_sitemap` and `is_random` hold a `bool`. `Default` is the declared defaults.

`QueryParser` is the parse-side methods over it: `init()`, `init_query_flags()`, `fill_query_vars()`,
`parse_query()`, `parse_tax_query()`, the search parsers, `parse_orderby()`, `parse_order()`, `set_404()`, `get()`,
`set()`, `get_queried_object()`, `get_queried_object_id()` and `is_main_query()`. Where WordPress passes `$this` to a
hook, the method takes an `owner`; a Rust caller passes the hooks contract's null. Every method PHP can throw in
returns `Result<_, QueryError>`, and a PHP `TypeError` or `Error` travels as `QueryError::Type` or
`QueryError::Thrown`.

The parser reaches outside through narrow ports, each with a neutral answer for a worker where its PHP target is not
declared:

| Port | Reaches | Neutral answer |
| --- | --- | --- |
| `PostObjects` | `get_page_by_path()`, `get_post()`, `get_post_type_object()` | null |
| `Request` | `is_admin()`, `wp_is_serving_rest_request()`, `empty( $_GET[…] )`, the main query | `false`; `true` for the `$_GET` test |
| `Formatting` | `wp_parse_args()`, `sanitize_title_for_query()`, `wp_basename()`, the search lowercasing | an array as is, an object's properties, else the input (a PHP adapter may parse a string with a declared `wp_parse_str()`); a title already a fixed point of `sanitize_title_with_dashes()` (at most 200 bytes), else `''`; the path; ASCII lowercased |
| `Translator` | `_x()` | the text |
| `ObjectValues` | an object's property, `instanceof`, `serialize()`; a live object's `foreach` pairs, `reset()` and `(array)` cast | `None`, `false`, php-serialize's bytes; no pairs, `false`, `array()` |
| `TaxQuery` | `get_taxonomies()`, `new WP_Tax_Query()`, its `get_sql()` | none, `None`, empty `join` and `where` |
| `Terms` | `get_term()`, `get_term_by()`, the slug sanitizer, `_make_cat_compat()`, the object taxonomies | null, `false`, the input, `array()` |
| `Users` | `is_user_logged_in()`, `get_current_user_id()`, `current_user_can()`, `get_user_by()`, `get_userdata()` | `false`, `0` |

## Running the query

`QueryRunner` is the run-side methods over the same `QueryState`: `query()`, `get_posts()`, `set_found_posts()`
(private in PHP, so it always runs `WP_Query`'s own body), `generate_cache_key()` (it writes `query_cache_key`) and
the deprecated `lazyload_term_meta()` and `lazyload_comment_meta()`. Every method is fallible, and takes an `owner`
where WordPress passes `$this` to a hook. `Clauses` holds the seven pieces `get_posts()` builds (`where`, `groupby`,
`join`, `orderby`, `distinct`, `fields`, `limits`), each as the filters left it, a `PhpValue`; `compact()` is the
array `posts_clauses` receives and `extract()` reads its answer back with `?? ''`.

`get_posts()` reads post types, statuses, `current_time( 'mysql' )`, the stickies' nested `get_posts()` and `__()`
through the posts and i18n contracts. It reaches the rest through these ports and provided methods, each with a
neutral answer (a provided method's default is its neutral answer, so a port written for 0.2.0 still compiles):

| Port | Reaches | Neutral answer |
| --- | --- | --- |
| `PostObjects` (provided) | `array_map( 'get_post' )`, `get_post_status()`, `_prime_post_caches()`, `_prime_post_parent_id_caches()`, `update_post_caches()`, `wp_queue_posts_for_term_meta_lazyload()` | `get_post()` of each; `false`; nothing |
| `ObjectValues` (provided) | `$object->$name = $value` | in place on a plain object; `Type` for a live one |
| `Notices` (provided) | `_deprecated_argument()` and `_deprecated_function()`, as `query_deprecated_argument()` and `query_deprecated_function()` | nothing |
| `Request` (provided) | `wp_using_ext_object_cache()` | `false` |
| `PostMimeTypes` | `wp_post_mime_type_where()` | `''` |
| `SqlText` | `$wpdb->placeholder_escape()`, `remove_placeholder_escape()`, `esc_sql()` | `''`; the text; `addslashes()` per scalar leaf, `''` for any other leaf |
| `QueryClock` | `microtime()` | the system clock in PHP's format |
| `HookRegistry` | `remove_all_filters()` | nothing |
| `Comments` | `_prime_comment_caches()` and `get_comment()` for the comment feed | no comments |
| `MenuItems` | `update_menu_item_cache()` | nothing |

`query_runner_suite` takes a factory: each case passes the statements it expects with their scripted `wpdb`
answers (`Reply`), and the factory builds a runner over the neutral ports and a `wpdb` double that answers them in
order and asserts every one was run.

## The loop and the conditionals

`QueryLoop` is the loop over the same `QueryState`: `next_post()`, `the_post()`, `have_posts()`, `rewind_posts()`,
the comment loop (`next_comment()`, `the_comment()`, `have_comments()`, `rewind_comments()`), and `setup_postdata()`,
`generate_postdata()` and `reset_postdata()`. `PostData` is the nine elements `generate_postdata()` gives, in
`compact()`'s order (`PostData::KEYS`); `None` stands for its `false`. `QueryConditionals` is the 13 `is_*()`
methods that take arguments or read options; the 18 that read one flag keep WordPress's own bodies. `is_tax()`
answers a `bool`, as PHP's `&&` does. Every method is fallible, and takes an `owner` where WordPress passes `$this`
to a hook.

The loop writes the PHP globals (`$post`, `$id`, the postdata globals, `$comment`) and reads `$wp_query` through
`Globals`. query.php's functions add these ports and provided methods:

| Port | Reaches | Neutral answer |
| --- | --- | --- |
| `Globals` | `$GLOBALS[…]`: read, write, `unset()` | an in-memory map |
| `Links` | `get_permalink()`, `user_trailingslashit()`, `trailingslashit()`, `wp_redirect()` | `''`; the link without trailing slashes; one trailing `/`; `false` |
| `RewriteRules` | `$wp_rewrite->using_permalinks()`, `get_random_base()`, `post_permalinks_share_random_base()`, `flush_rewrite_rules()` | `false`, `''`, `false`, nothing |
| `Responses` | `nocache_headers()`, `headers_sent()`, `header()` | nothing, `true`, nothing |
| `Random` | `wp_rand()`, `shuffle()` | a seeded xorshift; Fisher-Yates over it |
| `PostObjects` (provided) | `update_post_author_caches()`, `get_page_children()`, `update_post_cache()` | nothing; `array()`; nothing |
| `Request` (provided) | `$_SERVER['REQUEST_METHOD']`, `get_default_feed()` | none; `'rss2'` |
| `HookRegistry` (provided) | `current_filter()` and `current_action()`, as `query_current_filter()` and `query_current_action()` | `false` |
| `Terms` (provided) | `array_keys( $wp_taxonomies )` | none |
| `ObjectValues` (provided) | `$object[ $key ]`: read, `isset()`, write | a plain array as PHP's `[]` does; PHP's `Error` for a plain object; `Type` for a string or a live object |

`query_loop_suite` takes a factory: each case passes the `LoopWorld` it needs (options and registered taxonomies),
and the factory builds a `LoopUnderTest` over the neutral ports, with its globals and drains for the actions fired
and the deprecation notices raised.

## Install

```sh
cargo add speedyspec-wp-query-contracts
```

## Requirements

Rust 1.99.

## Example

A fresh date query state holds the defaults of `WP_Date_Query`'s properties, each as PHP holds it.

```rust
use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_query_contracts::DateQueryState;

let text = |s: &str| PhpValue::Str(s.as_bytes().to_vec());
let state = DateQueryState::default();
assert_eq!(state.relation, text("AND"));
assert_eq!(state.column, text("post_date"));
assert_eq!(state.compare, text("="));
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container (`speedyspec-container`). Bind
your own by implementing a port and binding it in its place.

**Ports:** `Comments`, `DateParser`, `DateQueries`, `Escaper`, `Formatting`, `Globals`, `HookRegistry`, `Links`,
`MenuItems`, `MetaQueries`, `MetaTables`, `Notices`, `ObjectStrings`, `ObjectValues`, `PostMimeTypes`,
`PostObjects`, `QueryClock`, `QueryConditionals`, `QueryLoop`, `QueryParser`, `QueryRunner`, `Random`, `Request`,
`Responses`, `RewriteRules`, `SqlText`, `TaxQuery`, `Terms`, `Translator`, `Users`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
