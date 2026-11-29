//! `WP_Date_Query` (class-wp-date-query.php, WordPress 7.2) as a plain state and the operations over it.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::QueryError;

/// The properties of `WP_Date_Query`, one field each, as PHP holds them: a plugin may assign any value to any of
/// them, and WordPress keeps what an override answers (`validate_column()`, `get_compare()`,
/// `sanitize_relation()`), so each is a `PhpValue`.
///
/// A plain object: it knows nothing about how a query is built. [`DateQueries`] operates on it.
#[derive(Clone, Debug, PartialEq)]
pub struct DateQueryState {
    /// `$queries` (L29): the sanitized query tree.
    pub queries: PhpValue,
    /// `$relation` (L37): `AND` or `OR`; defaults to `AND`.
    pub relation: PhpValue,
    /// `$column` (L45): the validated column; defaults to `post_date`.
    pub column: PhpValue,
    /// `$compare` (L54): the comparison operator; defaults to `=`.
    pub compare: PhpValue,
    /// `$time_keys` (L62): the keys that make a clause a first-order clause, in WordPress's order.
    pub time_keys: PhpValue,
}

impl Default for DateQueryState {
    /// The property defaults, as `new WP_Date_Query( array() )` leaves them.
    fn default() -> Self {
        let text = |s: &str| PhpValue::Str(s.as_bytes().to_vec());
        DateQueryState {
            queries: PhpValue::Array(Vec::new()),
            relation: text("AND"),
            column: text("post_date"),
            compare: text("="),
            time_keys: PhpValue::Array(
                [
                    "after",
                    "before",
                    "year",
                    "month",
                    "monthnum",
                    "week",
                    "w",
                    "dayofyear",
                    "day",
                    "dayofweek",
                    "dayofweek_iso",
                    "hour",
                    "minute",
                    "second",
                ]
                .iter()
                .enumerate()
                .map(|(i, k)| (speedyspec_php_serialize::PhpKey::Int(i as i64), text(k)))
                .collect(),
            ),
        }
    }
}

/// The operations of `WP_Date_Query` over a [`DateQueryState`].
///
/// A Rust-only caller passes the hooks contract's null value for `owner`, where WordPress passes `$this`.
/// `None` stands wherever WordPress returns `false`. [`QueryError::Type`] carries the `TypeError` PHP raises inside
/// WordPress's own code (`mktime()` of a non-numeric `year`, `str_contains()` of an array `column`, `strtoupper()`
/// of an array `relation`), at the point WordPress raises it.
pub trait DateQueries {
    /// `WP_Date_Query::__construct( $date_query, $default_column )` (L148): the state after the query is
    /// validated and sanitized. An empty or non-array query leaves the defaults.
    fn construct(
        &self,
        date_query: &PhpValue,
        default_column: &[u8],
    ) -> Result<DateQueryState, QueryError>;

    /// `sanitize_query( $queries, $parent_query )` (L189): the query with every clause normalized.
    fn sanitize_query(
        &self,
        state: &DateQueryState,
        queries: &PhpValue,
        parent_query: Option<&PhpValue>,
    ) -> Result<PhpValue, QueryError>;

    /// `get_compare( $query )` (L261): the clause's `compare` when it is a valid operator, the state's `compare`
    /// (`$this->compare`) as PHP interpolates it otherwise, bytes.
    fn get_compare(&self, state: &DateQueryState, query: &PhpValue) -> Result<Vec<u8>, QueryError>;

    /// `validate_date_values( $date_query )` (L283): whether the values are in range; it reports the ones that
    /// are not through [`Notices`](crate::Notices).
    fn validate_date_values(&self, date_query: &PhpValue) -> Result<bool, QueryError>;

    /// `validate_column( $column )` (L479), including the `date_query_valid_columns` filter (L516): the column
    /// when it is valid, `post_date` otherwise. `column` is the PHP string as it is, bytes; the answer keeps only
    /// `[a-zA-Z0-9_$.]`.
    fn validate_column(&self, column: &[u8]) -> Result<String, QueryError>;

    /// `get_sql()` (L563), including the `get_date_sql` filter (L576) which receives `owner` as `$this`: what the
    /// filter answered, exactly as it answered it (the ` AND ( … )` string unless a callback changed it).
    fn get_sql(&self, state: &DateQueryState, owner: &HookValue) -> Result<PhpValue, QueryError>;

    /// `build_value( $compare, $value )` (L823): the SQL for a value as WordPress returns it, a string for
    /// `IN`/`NOT IN` and `BETWEEN`/`NOT BETWEEN` and an int otherwise; `None` where WordPress returns `false`.
    fn build_value(&self, compare: &[u8], value: &PhpValue) -> Option<PhpValue>;

    /// `build_mysql_datetime( $datetime, $default_to_max )` (L896): a `Y-m-d H:i:s` datetime, `None` where
    /// WordPress returns `false`.
    fn build_mysql_datetime(
        &self,
        datetime: &PhpValue,
        default_to_max: bool,
    ) -> Result<Option<String>, QueryError>;

    /// `build_time_query( $column, $compare, $hour, $minute, $second )` (L982): the `HOUR()`/`MINUTE()`/`SECOND()`
    /// SQL as bytes, `None` where WordPress returns `false`. An unset part is [`PhpValue::Null`]. `column` and
    /// `compare` are interpolated as they are. An error is one PHP raises on the way (the database's, or the
    /// options API's).
    fn build_time_query(
        &self,
        column: &[u8],
        compare: &[u8],
        hour: &PhpValue,
        minute: &PhpValue,
        second: &PhpValue,
    ) -> Result<Option<Vec<u8>>, QueryError>;

    /// `sanitize_relation( $relation )` (L1067): `OR` or `AND`. [`QueryError::Type`] where WordPress raises a
    /// `TypeError` (`strtoupper()` of an array or object).
    fn sanitize_relation(&self, relation: &PhpValue) -> Result<String, QueryError>;
}
