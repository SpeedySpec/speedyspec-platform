//! The ports `WP_Query` reaches code through that is not ported yet: the taxonomy API, the term functions, the
//! user functions, the comment functions and the menu item cache.
//!
//! The taxonomy port rebinds these when it lands. Until then the PHP adapters call WordPress's own functions, and
//! each method's neutral answer is what an adapter gives where its PHP target is not declared (a worker that has
//! not loaded that part of WordPress).

use speedyspec_php_serialize::PhpValue;

use crate::QueryError;

/// A registered taxonomy as `parse_tax_query()` reads it (class-wp-query.php L1216–1225).
#[derive(Clone, Debug, PartialEq)]
pub struct QueryVarTaxonomy {
    /// The registry key, as PHP holds it (an all-digit name is an int key).
    pub name: PhpValue,
    /// `$t->query_var`: the query var's name, or `false` where the taxonomy has none.
    pub query_var: PhpValue,
    /// `! empty( $t->rewrite['hierarchical'] )`.
    pub hierarchical_rewrite: bool,
}

/// What `new WP_Tax_Query( $tax_query )` holds after its constructor (class-wp-query.php L1434).
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedTaxQuery {
    /// The `WP_Tax_Query` itself: the phase-1 live marker of the PHP object in a worker, a plain value for Rust.
    pub object: PhpValue,
    /// `$queries`: the sanitized query.
    pub queries: PhpValue,
    /// `$relation`: `AND` or `OR`.
    pub relation: PhpValue,
    /// `$queried_terms`: the terms by taxonomy that the query is for.
    pub queried_terms: PhpValue,
}

/// The taxonomy API `parse_tax_query()` builds `$this->tax_query` with.
pub trait TaxQuery {
    /// `get_taxonomies( array(), 'objects' )` (L1216), in registration order. Neutral: none.
    fn query_var_taxonomies(&self) -> Result<Vec<QueryVarTaxonomy>, QueryError>;

    /// `new WP_Tax_Query( $tax_query )` (L1434). `Ok(None)` where `WP_Tax_Query` isn't declared, and
    /// `$q->tax_query` is then null: the neutral answer.
    fn build(&self, tax_query: &PhpValue) -> Result<Option<ParsedTaxQuery>, QueryError>;

    /// `$tax_query->get_sql( $primary_table, $primary_id_column )` as it returns it (L2318, phase 3's consumer).
    /// `primary_table` and `primary_id_column` are bytes. Neutral: `array( 'join' => '', 'where' => '' )`.
    fn get_sql(
        &self,
        tax_query: &PhpValue,
        primary_table: &[u8],
        primary_id_column: &[u8],
    ) -> Result<PhpValue, QueryError>;
}

/// The term functions `parse_tax_query()` and `get_queried_object()` call.
pub trait Terms {
    /// `get_term( $term, $taxonomy )` (L4035): the term object as WordPress returns it. Neutral: null.
    fn get_term(&self, term: &PhpValue, taxonomy: &[u8]) -> Result<PhpValue, QueryError>;

    /// `get_term_by( $field, $value, $taxonomy )` (L4037, L4058). `field` is the PHP value as the caller holds it,
    /// not a string: get_term_by() tests it strictly against `'term_taxonomy_id'`, `'slug'`, `'name'` and the ID
    /// fields, then through a loose `switch`, so a `Stringable` or `true` takes another path than its text would
    /// (taxonomy.php L1127-L1173). `field` may be a live object, the phase-1 marker. Neutral: `false`.
    fn get_term_by(
        &self,
        field: &PhpValue,
        value: &PhpValue,
        taxonomy: &[u8],
    ) -> Result<PhpValue, QueryError>;

    /// `sanitize_term_field( 'slug', $value, 0, $taxonomy, 'db' )` (L1359–1370). Neutral: `value` unchanged.
    fn sanitize_term_slug(&self, value: &PhpValue, taxonomy: &[u8])
    -> Result<PhpValue, QueryError>;

    /// `_make_cat_compat( $term )` (L4069), which changes the term by reference: the term after the call.
    /// Neutral: `term` unchanged.
    fn make_cat_compat(&self, term: &PhpValue) -> Result<PhpValue, QueryError>;

    /// `get_taxonomies_for_attachments()` (L2330). Neutral: `array()`.
    fn taxonomies_for_attachments(&self) -> Result<PhpValue, QueryError>;

    /// `get_object_taxonomies( $object_type )` (L2330). Neutral: `array()`.
    fn object_taxonomies(&self, object_type: &PhpValue) -> Result<PhpValue, QueryError>;
}

/// The user functions `parse_search()` and `get_queried_object()` call, and phase 3's `get_posts()`.
pub trait Users {
    /// `is_user_logged_in()` (L1559). Neutral: `false`.
    fn is_user_logged_in(&self) -> Result<bool, QueryError>;

    /// `get_current_user_id()` (L2663). Neutral: `0`.
    fn get_current_user_id(&self) -> Result<u64, QueryError>;

    /// `current_user_can( $capability, ...$args )` (L2708). Neutral: `false`.
    fn current_user_can(
        &self,
        capability: &PhpValue,
        args: &[PhpValue],
    ) -> Result<bool, QueryError>;

    /// `get_user_by( $field, $value )` (L4095). Neutral: `false`.
    fn get_user_by(&self, field: &[u8], value: &PhpValue) -> Result<PhpValue, QueryError>;

    /// `get_userdata( $user_id )` (L4102). Neutral: `false`.
    fn get_userdata(&self, user_id: &PhpValue) -> Result<PhpValue, QueryError>;
}

/// The comment functions the comment feed reaches (comment.php; the comments port replaces it).
pub trait Comments {
    /// `_prime_comment_caches( $ids ); array_map( 'get_comment', $ids )` (L2925–2928, L3595–3599): the objects as
    /// PHP builds them, one per id in order, nulls included; `ids` are the comment feed's `get_col()` answer as PHP
    /// holds it. Neutral: none, so the feed is empty, as the design gives "no comments".
    fn feed_comments(&self, ids: &[PhpValue]) -> Result<Vec<PhpValue>, QueryError>;
}

/// `update_menu_item_cache( $posts )` (nav-menu.php L779), as `get_posts()` primes the menu items' objects for
/// `update_menu_item_cache` (L3691–3692).
pub trait MenuItems {
    /// `update_menu_item_cache( $posts )`, the posts as `get_posts()` holds them. Neutral: nothing.
    fn update_menu_item_cache(&self, posts: &PhpValue) -> Result<(), QueryError>;
}
