//! `WP_Meta_Query` (class-wp-meta-query.php, WordPress 7.2) as a plain state and the operations over it.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::QueryError;

/// The properties of `WP_Meta_Query`, one field each, as PHP holds them: a plugin may assign any value to any of
/// them, and WordPress keeps what it is given (an override's `sanitize_relation()` answer, a non-bool
/// `has_or_relation`), so each is a `PhpValue`.
///
/// A plain object: it knows nothing about how a query is built. [`MetaQueries`] operates on it.
/// `get_clauses()` (L838) and `has_or_relation()` (L919) read `clauses` and `has_or_relation` directly.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaQueryState {
    /// `$queries` (L32): the sanitized query tree; `array()` before the constructor runs.
    pub queries: PhpValue,
    /// `$relation` (L41): `AND` or `OR` once the constructor sanitizes the query, null before.
    pub relation: PhpValue,
    /// `$meta_table` (L49): the metadata table, set by `get_sql()`; null before.
    pub meta_table: PhpValue,
    /// `$meta_id_column` (L57): the metadata table's object id column, set by `get_sql()`; null before.
    pub meta_id_column: PhpValue,
    /// `$primary_table` (L65): the object table, set by `get_sql()`; null before.
    pub primary_table: PhpValue,
    /// `$primary_id_column` (L73): the object table's id column, set by `get_sql()`; null before.
    pub primary_id_column: PhpValue,
    /// `$table_aliases` (L81): the aliases of the tables already joined, `array()` by default.
    pub table_aliases: PhpValue,
    /// `$clauses` (L89): the first-order clauses by key, filled by `get_sql_for_clause()`.
    pub clauses: PhpValue,
    /// `$has_or_relation` (L97): whether an `OR` relation appears anywhere in the query, `false` by default.
    pub has_or_relation: PhpValue,
}

impl Default for MetaQueryState {
    /// The state before the constructor runs: `array()` for the arrays, null for the strings, `false`.
    fn default() -> Self {
        MetaQueryState {
            queries: PhpValue::Array(Vec::new()),
            relation: PhpValue::Null,
            meta_table: PhpValue::Null,
            meta_id_column: PhpValue::Null,
            primary_table: PhpValue::Null,
            primary_id_column: PhpValue::Null,
            table_aliases: PhpValue::Array(Vec::new()),
            clauses: PhpValue::Array(Vec::new()),
            has_or_relation: PhpValue::Bool(false),
        }
    }
}

/// The fragments `WP_Meta_Query::get_sql_for_clause()` returns (L565): `array( 'join' => array(), 'where' => array() )`.
///
/// Both are arrays: `get_sql_for_query()` (L477) counts the `where` entries and reads
/// `where[0]` to decide whether to parenthesise (L503-L510), and joins the `join` entries itself.
///
/// Each fragment is SQL text as bytes, as PHP's strings are: a meta key or value that is not UTF-8 (a latin1
/// site's `é` is the byte `0xE9`) reaches the SQL unchanged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClauseSql {
    /// `$sql['join']`: one `INNER JOIN` / `LEFT JOIN` string per join the clause adds.
    pub join: Vec<Vec<u8>>,
    /// `$sql['where']`: one condition string per `WHERE` fragment the clause adds.
    pub where_: Vec<Vec<u8>>,
}

/// The operations of `WP_Meta_Query` over a [`MetaQueryState`].
///
/// A Rust-only caller passes the hooks contract's null value for `owner`, where WordPress passes `$this`.
pub trait MetaQueries {
    /// `WP_Meta_Query::__construct( $meta_query )` (L169): the state after the query is sanitized, its
    /// `relation` through [`sanitize_relation`](MetaQueries::sanitize_relation). [`QueryError::Type`] where
    /// WordPress raises a `TypeError` inside a clause.
    fn construct(&self, meta_query: &PhpValue) -> Result<MetaQueryState, QueryError>;

    /// `sanitize_query( $queries )` (L193): the query with every clause normalized and `relation` set (each
    /// level's through [`sanitize_relation`](MetaQueries::sanitize_relation), and a first-order clause's own
    /// `relation` too). A clause left without `key` or `value` once an empty `value` is dropped is sanitized as a
    /// nested query. It also records `has_or_relation` on `state`.
    fn sanitize_query(
        &self,
        state: &mut MetaQueryState,
        queries: &PhpValue,
    ) -> Result<PhpValue, QueryError>;

    /// `sanitize_relation( $relation )` (L272, WordPress 7.1.5): `OR` when `relation` is a string that
    /// upper-cases to `OR`, `AND` for anything else (an array or a number included).
    fn sanitize_relation(&self, relation: &PhpValue) -> String;

    /// `parse_query_vars( $qv )` (L302): replaces `state` with the query built from `meta_key`, `meta_value`,
    /// `meta_compare`, `meta_type` and `meta_query` in `qv`.
    fn parse_query_vars(&self, state: &mut MetaQueryState, qv: &PhpValue)
    -> Result<(), QueryError>;

    /// `get_cast_for_type( $type )` (L350): the SQL `CAST` type for a `type` value. [`QueryError::Type`] where
    /// WordPress raises a `TypeError` (a non-empty array), as `get_sql()` does for the same `type`.
    fn get_cast_for_type(&self, ty: &PhpValue) -> Result<String, QueryError>;

    /// `get_sql( $type, $primary_table, $primary_id_column, $context )` (L388), including the `get_meta_sql`
    /// filter (L426). `owner` is the `WP_Meta_Query` object. `false` where the type has no meta table; otherwise
    /// what the filter answered, exactly as it answered it: `array( 'join' => …, 'where' => … )` unless a callback
    /// changed it (extra keys, or another value altogether, come back as they are). `ty`, `primary_table` and
    /// `primary_id_column` are PHP strings, bytes, interpolated into the SQL as they are.
    fn get_sql(
        &self,
        state: &mut MetaQueryState,
        owner: &HookValue,
        ty: &[u8],
        primary_table: &[u8],
        primary_id_column: &[u8],
        context: &HookValue,
    ) -> Result<PhpValue, QueryError>;

    /// `get_sql_for_clause( &$clause, $parent_query, $clause_key )` (L565). `owner` is passed to
    /// `find_compatible_table_alias()`; `clause` is updated as WordPress updates it by reference.
    ///
    /// WordPress keeps a reference to the clause in `$this->clauses` (`$this->clauses[ $clause_key ] =& $clause`,
    /// L672), so a caller who changes the clause afterwards changes `get_clauses()` too. Rust cannot share that
    /// slot: `state.clauses` holds a copy of the clause as it stands when the call returns. A PHP binding keeps
    /// WordPress's reference semantics itself.
    fn get_sql_for_clause(
        &self,
        state: &mut MetaQueryState,
        owner: &HookValue,
        clause: &mut PhpValue,
        parent_query: &PhpValue,
        clause_key: &[u8],
    ) -> Result<ClauseSql, QueryError>;

    /// `find_compatible_table_alias( $clause, $parent_query )` (L862), including the
    /// `meta_query_find_compatible_table_alias` filter (L905), which receives `owner` as `$this`. `None` where
    /// WordPress returns `false`; otherwise the alias as the SQL interpolates it, bytes.
    fn find_compatible_table_alias(
        &self,
        state: &MetaQueryState,
        owner: &HookValue,
        clause: &PhpValue,
        parent_query: &PhpValue,
    ) -> Result<Option<Vec<u8>>, QueryError>;
}
