//! `WP_Query` (class-wp-query.php, WordPress 7.2-RC2) as a plain state, and the methods that parse a query into it.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::QueryError;

/// One `WP_Query` property as the object holds it: `Some(value)` while it is set, `None` once `unset()` has
/// removed it (`init()` unsets eight, L559), so that `isset( $this->query )` is false and reading it raises PHP's
/// `Undefined property` warning.
pub type Slot = Option<PhpValue>;

/// `WP_Query`'s 31 `is_*` properties (L208–454), one field each.
///
/// Each is a [`Slot`] holding what PHP holds: WordPress and plugins assign them freely, and a plugin may assign a
/// non-bool. `is_sitemap` (L424) and `is_random` (L436) are the two typed `bool` properties, so they hold a `bool`.
///
/// `init_query_flags()` (L521) resets 30 of them to `false`. It does not reset `is_embed` (L368): only
/// `parse_query()` sets it, and an `init()` between two parses keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct QueryFlags {
    /// `$is_single` (L208).
    pub is_single: Slot,
    /// `$is_preview` (L216).
    pub is_preview: Slot,
    /// `$is_page` (L224).
    pub is_page: Slot,
    /// `$is_archive` (L232).
    pub is_archive: Slot,
    /// `$is_date` (L240).
    pub is_date: Slot,
    /// `$is_year` (L248).
    pub is_year: Slot,
    /// `$is_month` (L256).
    pub is_month: Slot,
    /// `$is_day` (L264).
    pub is_day: Slot,
    /// `$is_time` (L272).
    pub is_time: Slot,
    /// `$is_author` (L280).
    pub is_author: Slot,
    /// `$is_category` (L288).
    pub is_category: Slot,
    /// `$is_tag` (L296).
    pub is_tag: Slot,
    /// `$is_tax` (L304).
    pub is_tax: Slot,
    /// `$is_search` (L312).
    pub is_search: Slot,
    /// `$is_feed` (L320).
    pub is_feed: Slot,
    /// `$is_comment_feed` (L328).
    pub is_comment_feed: Slot,
    /// `$is_trackback` (L336).
    pub is_trackback: Slot,
    /// `$is_home` (L344).
    pub is_home: Slot,
    /// `$is_privacy_policy` (L352).
    pub is_privacy_policy: Slot,
    /// `$is_404` (L360).
    pub is_404: Slot,
    /// `$is_embed` (L368): the one flag `init_query_flags()` does not reset.
    pub is_embed: Slot,
    /// `$is_paged` (L376).
    pub is_paged: Slot,
    /// `$is_admin` (L384).
    pub is_admin: Slot,
    /// `$is_attachment` (L392).
    pub is_attachment: Slot,
    /// `$is_singular` (L401).
    pub is_singular: Slot,
    /// `$is_robots` (L409).
    pub is_robots: Slot,
    /// `$is_favicon` (L417).
    pub is_favicon: Slot,
    /// `public bool $is_sitemap` (L424): typed, so it is a `bool` once set.
    pub is_sitemap: Option<bool>,
    /// `public bool $is_random` (L436): typed, so it is a `bool` once set.
    pub is_random: Option<bool>,
    /// `$is_posts_page` (L446).
    pub is_posts_page: Slot,
    /// `$is_post_type_archive` (L454).
    pub is_post_type_archive: Slot,
}

impl Default for QueryFlags {
    /// The declared defaults: every flag `false`.
    fn default() -> Self {
        let off = || Some(PhpValue::Bool(false));
        QueryFlags {
            is_single: off(),
            is_preview: off(),
            is_page: off(),
            is_archive: off(),
            is_date: off(),
            is_year: off(),
            is_month: off(),
            is_day: off(),
            is_time: off(),
            is_author: off(),
            is_category: off(),
            is_tag: off(),
            is_tax: off(),
            is_search: off(),
            is_feed: off(),
            is_comment_feed: off(),
            is_trackback: off(),
            is_home: off(),
            is_privacy_policy: off(),
            is_404: off(),
            is_embed: off(),
            is_paged: off(),
            is_admin: off(),
            is_attachment: off(),
            is_singular: off(),
            is_robots: off(),
            is_favicon: off(),
            is_sitemap: Some(false),
            is_random: Some(false),
            is_posts_page: off(),
            is_post_type_archive: off(),
        }
    }
}

/// Every `WP_Query` property, public, protected and private, as the object holds it.
///
/// A plain object: it knows nothing about how a query is parsed or run, or about the PHP object it mirrors.
/// [`QueryParser`] operates on it. The private and protected properties are here because the parse methods read
/// and write them (`stopwords` caches the search stopwords, `query_vars_hash` and `query_vars_changed` track
/// re-parsing). [`Default`] is the declared defaults, the state of `new WP_Query()` before it parses anything.
#[derive(Clone, Debug, PartialEq)]
pub struct QueryState {
    /// `$query` (L31): the query vars as the caller gave them; null by default, unset by `init()`.
    pub query: Slot,
    /// `$query_vars` (L39): the parsed query vars; `array()` by default.
    pub query_vars: Slot,
    /// `$tax_query` (L47): the `WP_Tax_Query` (the phase-1 live marker of the PHP object); null by default.
    pub tax_query: Slot,
    /// `$meta_query` (L55): the `WP_Meta_Query`; `false` by default.
    pub meta_query: Slot,
    /// `$date_query` (L63): the `WP_Date_Query`; `false` by default.
    pub date_query: Slot,
    /// `$queried_object` (L73): null by default, unset by `init()`.
    pub queried_object: Slot,
    /// `$queried_object_id` (L81): null by default, unset by `init()`.
    pub queried_object_id: Slot,
    /// `$request` (L89): the SQL, null by default, unset by `init()`.
    pub request: Slot,
    /// `$posts` (L97): null by default, unset by `init()`.
    pub posts: Slot,
    /// `$post_count` (L105): `0` by default.
    pub post_count: Slot,
    /// `$current_post` (L113): `-1` by default.
    pub current_post: Slot,
    /// `$before_loop` (L121): `true` by default.
    pub before_loop: Slot,
    /// `$in_the_loop` (L129): `false` by default.
    pub in_the_loop: Slot,
    /// `$post` (L140): null by default, unset by `init()`.
    pub post: Slot,
    /// `$comments` (L148): null by default, unset by `init()`.
    pub comments: Slot,
    /// `$comment_count` (L156): `0` by default.
    pub comment_count: Slot,
    /// `$current_comment` (L164): `-1` by default.
    pub current_comment: Slot,
    /// `$comment` (L172): null by default, unset by `init()`.
    pub comment: Slot,
    /// `$found_posts` (L183): `0` by default.
    pub found_posts: Slot,
    /// `$max_num_pages` (L192): `0` by default.
    pub max_num_pages: Slot,
    /// `$max_num_comment_pages` (L200): `0` by default.
    pub max_num_comment_pages: Slot,
    /// The 31 `is_*` properties (L208–454).
    pub flags: QueryFlags,
    /// `$thumbnails_cached` (L481): `false` by default.
    pub thumbnails_cached: Slot,
    /// `private $query_vars_hash` (L464): `md5( serialize( $this->query_vars ) )` once parsed; `false` by default.
    pub query_vars_hash: Slot,
    /// `private $query_vars_changed` (L473): `true` by default.
    pub query_vars_changed: Slot,
    /// `protected $allow_query_attachment_by_filename` (L489): `false` by default.
    pub allow_query_attachment_by_filename: Slot,
    /// `private $stopwords` (L497): the cached search stopwords; null (not yet cached) by default.
    pub stopwords: Slot,
    /// `private $compat_fields` (L499): `array( 'query_vars_hash', 'query_vars_changed' )`.
    pub compat_fields: Slot,
    /// `private $compat_methods` (L501): `array( 'init_query_flags', 'parse_tax_query' )`.
    pub compat_methods: Slot,
    /// `private $query_cache_key` (L512): `''` by default.
    pub query_cache_key: Slot,
}

/// A PHP list of strings.
fn list(items: &[&str]) -> PhpValue {
    PhpValue::Array(
        items
            .iter()
            .enumerate()
            .map(|(i, s)| (PhpKey::Int(i as i64), PhpValue::Str(s.as_bytes().to_vec())))
            .collect(),
    )
}

impl Default for QueryState {
    /// The declared defaults (L31–512), every property set.
    fn default() -> Self {
        let null = || Some(PhpValue::Null);
        let int = |n: i64| Some(PhpValue::Int(n));
        let bool = |b: bool| Some(PhpValue::Bool(b));
        QueryState {
            query: null(),
            query_vars: Some(PhpValue::Array(Vec::new())),
            tax_query: null(),
            meta_query: bool(false),
            date_query: bool(false),
            queried_object: null(),
            queried_object_id: null(),
            request: null(),
            posts: null(),
            post_count: int(0),
            current_post: int(-1),
            before_loop: bool(true),
            in_the_loop: bool(false),
            post: null(),
            comments: null(),
            comment_count: int(0),
            current_comment: int(-1),
            comment: null(),
            found_posts: int(0),
            max_num_pages: int(0),
            max_num_comment_pages: int(0),
            flags: QueryFlags::default(),
            thumbnails_cached: bool(false),
            query_vars_hash: bool(false),
            query_vars_changed: bool(true),
            allow_query_attachment_by_filename: bool(false),
            stopwords: null(),
            compat_fields: Some(list(&["query_vars_hash", "query_vars_changed"])),
            compat_methods: Some(list(&["init_query_flags", "parse_tax_query"])),
            query_cache_key: Some(PhpValue::Str(Vec::new())),
        }
    }
}

/// `WP_Query`'s parse-side methods over a [`QueryState`].
///
/// `owner` is `$this` where WordPress passes it to a hook (the `parse_query`, `parse_tax_query` and `set_404`
/// actions and the `post_search_columns` filter) or compares it (`is_main_query()`); a Rust-only
/// caller passes the hooks contract's null value. A method is fallible wherever PHP code can run inside it: a
/// hook, an override, `__toString()`, a PHP adapter, or an engine `TypeError` (as [`QueryError::Type`]) or other
/// `Error` (as [`QueryError::Thrown`]).
pub trait QueryParser {
    /// `init()` (L559): unsets `posts`, `query`, `queried_object`, `queried_object_id`, `request`, `post`,
    /// `comments` and `comment`; resets `query_vars` to `array()` and the loop and count properties to their
    /// defaults; then `init_query_flags()`.
    fn init(&self, state: &mut QueryState);

    /// `init_query_flags()` (L521): every flag `false` except `is_embed`, which it leaves as it is.
    fn init_query_flags(&self, state: &mut QueryState);

    /// `fill_query_vars( $query_vars )` (L600): the query vars with every public key WordPress knows that is
    /// missing filled with `''`, and the array keys with `array()`.
    fn fill_query_vars(&self, query_vars: &PhpValue) -> Result<PhpValue, QueryError>;

    /// `parse_query( $query = '' )` (L827): parses `query` (or, when it is empty and `query` is set on `state`,
    /// re-parses that) into `query_vars` and the flags, firing the `parse_query` action with `owner`.
    fn parse_query(
        &self,
        state: &mut QueryState,
        owner: &HookValue,
        query: &PhpValue,
    ) -> Result<(), QueryError>;

    /// `parse_tax_query( &$query_vars )` (L1201): builds `state.tax_query` from the taxonomy query vars, updating
    /// `query_vars` as WordPress updates it by reference, and fires the `parse_tax_query` action with `owner`.
    fn parse_tax_query(
        &self,
        state: &mut QueryState,
        owner: &HookValue,
        query_vars: &mut PhpValue,
    ) -> Result<(), QueryError>;

    /// `parse_search( &$query_vars )` (L1456): the search SQL, bytes, with `query_vars` updated by reference
    /// (`s`, `search_terms`, `search_terms_count`, `search_orderby_title`). `owner` reaches `is_main_query()`
    /// and the `post_search_columns` filter.
    fn parse_search(
        &self,
        state: &mut QueryState,
        owner: &HookValue,
        query_vars: &mut PhpValue,
    ) -> Result<Vec<u8>, QueryError>;

    /// `parse_search_terms( $terms )` (L1579): the terms that are not stopwords.
    fn parse_search_terms(
        &self,
        state: &mut QueryState,
        terms: &PhpValue,
    ) -> Result<PhpValue, QueryError>;

    /// `get_search_stopwords()` (L1615): the stopwords, translated and filtered, cached in `state.stopwords`.
    fn get_search_stopwords(&self, state: &mut QueryState) -> Result<PhpValue, QueryError>;

    /// `parse_search_order( &$query_vars )` (L1662): the search `ORDER BY` SQL, bytes.
    fn parse_search_order(
        &self,
        state: &QueryState,
        query_vars: &PhpValue,
    ) -> Result<Vec<u8>, QueryError>;

    /// `parse_orderby( $orderby )` (L1721): the `ORDER BY` column SQL, bytes; `None` where WordPress returns
    /// `false`.
    fn parse_orderby(
        &self,
        state: &mut QueryState,
        orderby: &PhpValue,
    ) -> Result<Option<Vec<u8>>, QueryError>;

    /// `parse_order( $order )` (L1849): `ASC` for a string that upper-cases to `ASC`, `DESC` for anything else.
    fn parse_order(&self, order: &PhpValue) -> &'static str;

    /// `set_404()` (L1866): resets the flags, sets `is_404`, keeps `is_feed`, and fires the `set_404` action with
    /// `owner`.
    fn set_404(&self, state: &mut QueryState, owner: &HookValue) -> Result<(), QueryError>;

    /// `get( $query_var, $default_value = '' )` (L1895): `$this->query_vars[ $query_var ] ?? $default_value`.
    fn get(
        &self,
        state: &QueryState,
        query_var: &PhpValue,
        default_value: &PhpValue,
    ) -> Result<PhpValue, QueryError>;

    /// `set( $query_var, $value )` (L1907): `$this->query_vars[ $query_var ] = $value`.
    fn set(
        &self,
        state: &mut QueryState,
        query_var: &PhpValue,
        value: PhpValue,
    ) -> Result<(), QueryError>;

    /// `get_queried_object()` (L4021): the object the query is for. It is cached in `state.queried_object` (its
    /// id in `queried_object_id`) while `isset()` holds, so an explicit null recomputes it.
    fn get_queried_object(&self, state: &mut QueryState) -> Result<PhpValue, QueryError>;

    /// `get_queried_object_id()` (L4119): `get_queried_object()`, then `$this->queried_object_id ?? 0`.
    fn get_queried_object_id(&self, state: &mut QueryState) -> Result<PhpValue, QueryError>;

    /// `is_main_query()` (L4877): `$GLOBALS['wp_the_query'] === $this`, for `owner`.
    fn is_main_query(&self, owner: &HookValue) -> bool;
}
