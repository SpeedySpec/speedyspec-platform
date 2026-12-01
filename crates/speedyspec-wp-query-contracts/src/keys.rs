//! The container keys the query implementations bind under.

/// The key the `WP_Meta_Query` implementation ([`MetaQueries`](crate::MetaQueries)) binds under.
pub const META_QUERIES: &str = "SpeedySpec\\WpQuery\\MetaQueries";

/// The key the `WP_Date_Query` implementation ([`DateQueries`](crate::DateQueries)) binds under.
pub const DATE_QUERIES: &str = "SpeedySpec\\WpQuery\\DateQueries";

/// The key the `WP_Query` parse-side implementation ([`QueryParser`](crate::QueryParser)) binds under.
pub const QUERY_PARSER: &str = "SpeedySpec\\WpQuery\\QueryParser";

/// The key the `WP_Query` run-side implementation ([`QueryRunner`](crate::QueryRunner)) binds under.
pub const QUERY_RUNNER: &str = "SpeedySpec\\WpQuery\\QueryRunner";

/// The key the taxonomy API port ([`TaxQuery`](crate::TaxQuery)) binds under. It lives in the contracts so the
/// taxonomy port can bind its own implementation here without depending on the query's PHP crate.
pub const TAX_QUERY: &str = "SpeedySpec\\WpQuery\\TaxQuery";

/// The key the term functions port ([`Terms`](crate::Terms)) binds under; in the contracts for the same reason.
pub const TERMS: &str = "SpeedySpec\\WpQuery\\Terms";

/// The key the user functions port ([`Users`](crate::Users)) binds under; in the contracts for the same reason.
pub const USERS: &str = "SpeedySpec\\WpQuery\\Users";

/// The key the comment functions port ([`Comments`](crate::Comments)) binds under. It lives in the contracts so a
/// comments port can bind its own implementation here without depending on the query's PHP crate.
pub const COMMENTS: &str = "SpeedySpec\\WpQuery\\Comments";

/// The key the `WP_Query` loop and postdata implementation ([`QueryLoop`](crate::QueryLoop)) binds under.
pub const QUERY_LOOP: &str = "SpeedySpec\\WpQuery\\QueryLoop";

/// The key the `WP_Query` conditionals implementation ([`QueryConditionals`](crate::QueryConditionals)) binds under.
pub const QUERY_CONDITIONALS: &str = "SpeedySpec\\WpQuery\\QueryConditionals";

/// The key the link templates port ([`Links`](crate::Links)) binds under. It lives in the contracts so the
/// link-template port can bind its own implementation here without depending on the query's PHP crate.
pub const LINKS: &str = "SpeedySpec\\WpQuery\\Links";
