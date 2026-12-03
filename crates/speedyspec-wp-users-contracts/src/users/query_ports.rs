//! The ports querying and counting users reaches code this port doesn't own through (WordPress 7.2-RC2): the query
//! area's meta and date queries, post.php, wpdb's text helpers, `did_action()` and cron.php.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::UserError;

/// The `WP_Meta_Query` and `WP_Date_Query` objects `WP_User_Query::prepare_query()` builds (class-wp-user-query.php
/// L379-L659). A meta query crosses as the live object (a [`HookValue`]), so `$this->meta_query` is the object
/// WordPress builds. When a class is undeclared the call fails as WordPress does (PHP's "Class not found" `Error`),
/// never a neutral answer: a query without its meta or date clauses would answer users it must not.
pub trait UserQueryClauses {
    /// `new WP_Meta_Query()` (L379).
    fn new_meta_query(&self) -> Result<HookValue, UserError>;
    /// `$meta->parse_query_vars( $qv )` (L380).
    fn meta_parse_query_vars(&self, meta: &HookValue, qv: &PhpValue) -> Result<(), UserError>;
    /// `$meta->queries` (L512, L560).
    fn meta_queries(&self, meta: &HookValue) -> Result<PhpValue, UserError>;
    /// `$meta->queries = $queries` (L586-L588, L605).
    fn set_meta_queries(&self, meta: &HookValue, queries: &PhpValue) -> Result<(), UserError>;
    /// `$meta->get_sql( 'user', $primary_table, 'ID', $context )` (L609): the `join`/`where` array, or `false`.
    fn meta_get_sql(
        &self,
        meta: &HookValue,
        primary_table: &[u8],
        context: &HookValue,
    ) -> Result<PhpValue, UserError>;
    /// `$meta->has_or_relation()` (L613).
    fn meta_has_or_relation(&self, meta: &HookValue) -> Result<bool, UserError>;
    /// `$meta->get_clauses()` (L655-L660 through `parse_orderby()`, L1022).
    fn meta_clauses(&self, meta: &HookValue) -> Result<PhpValue, UserError>;
    /// `( new WP_Date_Query( $date_query, 'user_registered' ) )->get_sql()` (L764-L767).
    fn date_query_sql(&self, date_query: &PhpValue) -> Result<PhpValue, UserError>;
}

/// post.php's functions the user query and the post counts call. Neutral: `WHERE 1 = 0` and `array()`.
pub trait UserQueryPosts {
    /// `get_posts_by_author_sql( $post_type, $full, $post_author, $public_only )` (post.php; user.php L622, L677).
    fn posts_by_author_sql(
        &self,
        post_type: &PhpValue,
        full: bool,
        author: &PhpValue,
        public_only: &PhpValue,
    ) -> Result<Vec<u8>, UserError>;
    /// `get_post_types( array( 'public' => true ) )` (class-wp-user-query.php L322).
    fn public_post_types(&self) -> Result<PhpValue, UserError>;
}

/// wpdb's text helpers the wpdb contract lacks (class-wp-user-query.php L1058, L733).
pub trait SqlText {
    /// `$wpdb->placeholder_escape()`, bytes. Neutral: none (an empty string).
    fn placeholder_escape(&self) -> Vec<u8>;
    /// `$wpdb->remove_placeholder_escape( $text )`, bytes. Neutral: `text` unchanged.
    fn remove_placeholder_escape(&self, text: &[u8]) -> Result<Vec<u8>, UserError>;
    /// `esc_sql( $data )`, arrays included: `$wpdb->_escape()`. Neutral: RC2's `_real_escape()` without a
    /// connection, leaf by leaf: `''` for a leaf that isn't scalar, else `addslashes()` of its string form.
    fn esc_sql(&self, data: &PhpValue) -> Result<PhpValue, UserError>;
}

/// `did_action()` (plugin.php), which the hooks contract lacks. Neutral: 0.
pub trait ActionCounts {
    /// `did_action( $name )`: how many times the action has fired.
    fn did_action(&self, name: &str) -> Result<i64, UserError>;
}

/// cron.php and load.php's functions `wp_schedule_update_user_counts()` calls (user.php L1593-L1601). Neutral:
/// nothing scheduled (`false`), scheduling refused (`false`), not installing, the system clock.
pub trait CountSchedule {
    /// `wp_next_scheduled( $hook )`: the timestamp, or `false`.
    fn next_scheduled(&self, hook: &str) -> Result<HookValue, UserError>;
    /// `wp_schedule_event( $timestamp, $recurrence, $hook )`: `true`, `false` or a `WP_Error`, as it is.
    fn schedule_event(
        &self,
        timestamp: i64,
        recurrence: &str,
        hook: &str,
    ) -> Result<HookValue, UserError>;
    /// `wp_installing()`.
    fn installing(&self) -> Result<bool, UserError>;
    /// PHP's `time()`.
    fn time(&self) -> i64;
}
