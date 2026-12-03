//! Querying and counting users (class-wp-user-query.php and user.php, WordPress 7.2-RC2): `WP_User_Query`'s state,
//! the query surface and the count surface.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::UserError;

/// `WP_User_Query`'s eleven declared properties, in declaration order (class-wp-user-query.php L26-L67).
pub const USER_QUERY_PROPERTIES: [&str; 11] = [
    "query_vars",
    "results",
    "total_users",
    "meta_query",
    "request",
    "compat_fields",
    "query_fields",
    "query_from",
    "query_where",
    "query_orderby",
    "query_limit",
];

/// A `WP_User_Query` object's declared properties (class-wp-user-query.php L26-L67), each as PHP holds it.
///
/// During a PHP request the object is authoritative: an implementation reads these at entry and writes back what
/// changed whenever a hook receives the object, and at exit.
#[derive(Debug, Clone, PartialEq)]
pub struct UserQueryState {
    /// `public $query_vars = array()` (L26), the query variables after `fill_query_vars()`.
    pub query_vars: PhpValue,
    /// `private $results` (L34), the ids, rows or `WP_User` objects found.
    pub results: PhpValue,
    /// `private $total_users = 0` (L35), `SELECT FOUND_ROWS()` when `count_total` is set.
    pub total_users: PhpValue,
    /// `public $meta_query = false` (L42), the `WP_Meta_Query` the query built.
    pub meta_query: PhpValue,
    /// `public $request` (L50), the `SELECT` statement `query()` ran.
    pub request: PhpValue,
    /// `private $compat_fields = array( 'results', 'total_users' )` (L52), the private names the magic methods reach.
    pub compat_fields: PhpValue,
    /// `public $query_fields` (L63).
    pub query_fields: PhpValue,
    /// `public $query_from` (L64).
    pub query_from: PhpValue,
    /// `public $query_where` (L65).
    pub query_where: PhpValue,
    /// `public $query_orderby` (L66).
    pub query_orderby: PhpValue,
    /// `public $query_limit` (L67).
    pub query_limit: PhpValue,
}

impl Default for UserQueryState {
    /// RC2's defaults: `array()`, `null`, `0`, `false`, `null`, `array( 'results', 'total_users' )`, then five `null`s.
    fn default() -> Self {
        Self {
            query_vars: PhpValue::Array(Vec::new()),
            results: PhpValue::Null,
            total_users: PhpValue::Int(0),
            meta_query: PhpValue::Bool(false),
            request: PhpValue::Null,
            compat_fields: PhpValue::Array(vec![
                (PhpKey::Int(0), PhpValue::Str(b"results".to_vec())),
                (PhpKey::Int(1), PhpValue::Str(b"total_users".to_vec())),
            ]),
            query_fields: PhpValue::Null,
            query_from: PhpValue::Null,
            query_where: PhpValue::Null,
            query_orderby: PhpValue::Null,
            query_limit: PhpValue::Null,
        }
    }
}

/// `WP_User_Query` and `get_users()` from Rust. `owner` is the `WP_User_Query` object hooks receive as `$this`; a
/// Rust-only caller passes null.
pub trait UserQueries {
    /// `WP_User_Query::fill_query_vars( $args )` (L92-L127): RC2's 29 defaults merged under `args`.
    fn fill_query_vars(&self, args: &PhpValue) -> Result<PhpValue, UserError>;

    /// `WP_User_Query::prepare_query( $query )` (L265-L773): the clauses, `pre_get_users` and `pre_user_query`
    /// included.
    fn prepare_query(
        &self,
        state: &mut UserQueryState,
        owner: &HookValue,
        query: &PhpValue,
    ) -> Result<(), UserError>;

    /// `WP_User_Query::query()` (L782-L902): `users_pre_query`, the salted `user-queries` cache, the statements and
    /// `found_users_query`.
    fn query(&self, state: &mut UserQueryState, owner: &HookValue) -> Result<(), UserError>;

    /// `WP_User_Query::get_search_sql( $search, $columns, $wild )` (L941-L958).
    fn get_search_sql(
        &self,
        search: &PhpValue,
        columns: &PhpValue,
        wild: &PhpValue,
    ) -> Result<Vec<u8>, UserError>;

    /// `WP_User_Query::parse_orderby( $orderby )` (L993-L1039): the `ORDER BY` term, `false` for an unknown name.
    /// It may append the post count's join to `query_from`.
    fn parse_orderby(
        &self,
        state: &mut UserQueryState,
        orderby: &PhpValue,
    ) -> Result<PhpValue, UserError>;

    /// `get_users( $args )` (user.php L885-L893): `(array)` of the query's results.
    fn get_users(&self, args: &PhpValue) -> Result<HookValue, UserError>;
}

/// user.php's counting functions from Rust.
pub trait UserCounts {
    /// `count_users( $strategy, $site_id )` (user.php L1384-L1494).
    fn count_users(&self, strategy: &PhpValue, site_id: &PhpValue) -> Result<PhpValue, UserError>;

    /// `get_user_count( $network_id )` (user.php L1508-L1522).
    fn get_user_count(&self, network_id: &PhpValue) -> Result<i64, UserError>;

    /// `wp_is_large_user_count( $network_id )` (user.php L1613-L1638): the `wp_is_large_user_count` filter's answer
    /// as it is.
    fn is_large_user_count(&self, network_id: &PhpValue) -> Result<HookValue, UserError>;

    /// `wp_maybe_update_user_counts( $network_id )` (user.php L1532-L1552): `false`, or `wp_update_user_counts()`'s
    /// answer.
    fn maybe_update_user_counts(&self, network_id: &PhpValue) -> Result<HookValue, UserError>;

    /// `wp_update_user_counts( $network_id )` (user.php L1563-L1586).
    fn update_user_counts(&self, network_id: &PhpValue) -> Result<bool, UserError>;

    /// `wp_schedule_update_user_counts()` (user.php L1593-L1601).
    fn schedule_update_user_counts(&self) -> Result<(), UserError>;

    /// `wp_get_users_with_no_role( $site_id )` (user.php L3785-L3815): `$wpdb->get_col()`'s strings.
    fn users_with_no_role(&self, site_id: &PhpValue) -> Result<PhpValue, UserError>;

    /// `count_user_posts( $userid, $post_type, $public_only )` (user.php L616-L646): the `get_usernumposts`
    /// filter's answer as it is.
    fn count_user_posts(
        &self,
        user_id: &PhpValue,
        post_type: &PhpValue,
        public_only: &PhpValue,
    ) -> Result<HookValue, UserError>;

    /// `count_many_users_posts( $users, $post_type, $public_only )` (user.php L661-L713).
    fn count_many_users_posts(
        &self,
        users: &PhpValue,
        post_type: &PhpValue,
        public_only: &PhpValue,
    ) -> Result<HookValue, UserError>;
}
