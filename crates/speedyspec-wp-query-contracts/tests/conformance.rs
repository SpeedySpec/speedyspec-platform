//! The conformance suites compile and can be called. The meta query cases run against the server's implementation;
//! the date query cases too. Run with `--features conformance`.
#![cfg(feature = "conformance")]

use speedyspec_wp_query_contracts::conformance::{date_queries_suite, meta_queries_suite};

#[test]
fn the_suites_are_callable() {
    let _: fn(&dyn speedyspec_wp_query_contracts::MetaQueries) = meta_queries_suite;
    let _: fn(&dyn speedyspec_wp_query_contracts::DateQueries, &dyn Fn() -> Vec<String>) =
        date_queries_suite;
}
