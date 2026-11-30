//! `WP_Query`'s run side (class-wp-query.php, WordPress 7.2-RC2): the clauses `get_posts()` builds, and the methods
//! that run the query.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{QueryError, QueryState};

/// The seven pieces `get_posts()` builds (L2947 `$pieces`), each as the filters left it: a string, or whatever a
/// callback returned (it is interpolated later, as PHP does).
///
/// A plain value: `compact( $pieces )` is what `posts_clauses` and `posts_clauses_request` receive (L3049, L3183),
/// and [`Clauses::extract`] is the `$clauses['x'] ?? ''` that reads their answer back.
#[derive(Clone, Debug, PartialEq)]
pub struct Clauses {
    /// `$where`.
    pub r#where: PhpValue,
    /// `$groupby`.
    pub groupby: PhpValue,
    /// `$join`.
    pub join: PhpValue,
    /// `$orderby`.
    pub orderby: PhpValue,
    /// `$distinct`.
    pub distinct: PhpValue,
    /// `$fields`.
    pub fields: PhpValue,
    /// `$limits`.
    pub limits: PhpValue,
}

impl Clauses {
    /// `$pieces`, in WordPress's order (where, groupby, join, orderby, distinct, fields, limits).
    pub const PIECES: [&'static str; 7] = [
        "where", "groupby", "join", "orderby", "distinct", "fields", "limits",
    ];

    /// The pieces in [`Clauses::PIECES`] order.
    fn pieces(&self) -> [&PhpValue; 7] {
        [
            &self.r#where,
            &self.groupby,
            &self.join,
            &self.orderby,
            &self.distinct,
            &self.fields,
            &self.limits,
        ]
    }

    /// `compact( $pieces )`: an array of the seven pieces keyed by name, in [`Clauses::PIECES`] order.
    pub fn compact(&self) -> PhpValue {
        PhpValue::Array(
            Self::PIECES
                .iter()
                .zip(self.pieces())
                .map(|(name, value)| (PhpKey::Str(name.as_bytes().to_vec()), value.clone()))
                .collect(),
        )
    }

    /// `$clauses['x'] ?? ''` per piece (L3051–3057, L3185–3191), from an array (the caller has applied `(array)`).
    ///
    /// A piece the array lacks, or holds as null, is `''`; any other value is kept as given. Anything but an array
    /// gives seven `''`.
    pub fn extract(clauses: &PhpValue) -> Clauses {
        let piece = |name: &str| {
            let PhpValue::Array(items) = clauses else {
                return PhpValue::Str(Vec::new());
            };
            items
                .iter()
                .find(|(k, _)| matches!(k, PhpKey::Str(key) if key.as_slice() == name.as_bytes()))
                .map(|(_, v)| v)
                .filter(|v| !matches!(v, PhpValue::Null))
                .cloned()
                .unwrap_or(PhpValue::Str(Vec::new()))
        };
        Clauses {
            r#where: piece("where"),
            groupby: piece("groupby"),
            join: piece("join"),
            orderby: piece("orderby"),
            distinct: piece("distinct"),
            fields: piece("fields"),
            limits: piece("limits"),
        }
    }
}

/// `WP_Query`'s run-side methods over a [`QueryState`]. `owner` is `$this` where WordPress passes it to a hook.
///
/// `owner` reaches `pre_get_posts`, every `posts_*` filter, `post_limits*`, `comment_feed_*`, `split_the_query`,
/// `posts_request_ids`, `found_posts_query`, `found_posts`, `the_preview`, `posts_results`, `the_posts` and
/// `get_meta_sql`; a Rust-only caller passes the hooks contract's null value. Every method is fallible: each fires
/// hooks, or `_deprecated_function`'s action, and a PHP `TypeError` or other `Error` travels as
/// [`QueryError::Type`] or [`QueryError::Thrown`].
pub trait QueryRunner {
    /// `query( $query )` (L4003): `init()`, `$this->query = wp_parse_args( $query )`, `$this->query_vars =
    /// $this->query`, then `get_posts()`'s answer.
    fn query(
        &self,
        state: &mut QueryState,
        owner: &HookValue,
        query: &PhpValue,
    ) -> Result<PhpValue, QueryError>;

    /// `get_posts()` (L1928–3700): parses the query, builds and filters the clauses, runs the request (split into
    /// an ID request where WordPress splits it) or answers it from the query cache, and stores the posts, the
    /// counts and the request in `state`. The answer is `$this->posts`, or the `id=>parent` map for `fields`
    /// `id=>parent`.
    fn get_posts(&self, state: &mut QueryState, owner: &HookValue) -> Result<PhpValue, QueryError>;

    /// `set_found_posts( $query_vars, $limits )` (L3713): `found_posts` from `SELECT FOUND_ROWS()` (through the
    /// `found_posts_query` filter) where there are limits, else from the posts, through the `found_posts` filter;
    /// then `max_num_pages` where there are limits. It returns early for `no_found_rows` or an empty posts array.
    ///
    /// Private in PHP, so it always runs WP_Query's own body; phase 4's one-line body calls it.
    fn set_found_posts(
        &self,
        state: &mut QueryState,
        owner: &HookValue,
        query_vars: &PhpValue,
        limits: &PhpValue,
    ) -> Result<(), QueryError>;

    /// `generate_cache_key( $args, $sql )` (L5055): `wp_query:` and the md5 of the sorted, placeholder-free
    /// arguments' `serialize()` and the SQL. Writes `state.query_cache_key` and returns it.
    ///
    /// Every string leaf whose text contains `$wpdb->placeholder_escape()` goes through
    /// `remove_placeholder_escape()` (L5120–5135). An empty escape (the neutral [`SqlText`](crate::SqlText)) is
    /// contained in every string, so every string leaf goes through it; an implementation keeps that, as PHP does.
    fn generate_cache_key(
        &self,
        state: &mut QueryState,
        args: &PhpValue,
        sql: &[u8],
    ) -> Result<Vec<u8>, QueryError>;

    /// `lazyload_term_meta( $check, $term_id )` (L5172): `_deprecated_function()`, then `check`.
    fn lazyload_term_meta(
        &self,
        check: PhpValue,
        term_id: &PhpValue,
    ) -> Result<PhpValue, QueryError>;

    /// `lazyload_comment_meta( $check, $comment_id )` (L5187): `_deprecated_function()`, then `check`.
    fn lazyload_comment_meta(
        &self,
        check: PhpValue,
        comment_id: &PhpValue,
    ) -> Result<PhpValue, QueryError>;
}
