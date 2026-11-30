//! The conformance suites compile and can be called. The meta query cases run against the server's implementation;
//! the date query, query parser, query runner and query loop cases too. Run with `--features conformance`.
#![cfg(feature = "conformance")]

use speedyspec_wp_query_contracts::QueryRunner;
use speedyspec_wp_query_contracts::conformance::{
    LoopUnderTest, LoopWorld, Reply, date_queries_suite, meta_queries_suite, query_loop_suite,
    query_parser_suite, query_runner_suite,
};

#[test]
fn the_suites_are_callable() {
    let _: fn(&dyn speedyspec_wp_query_contracts::MetaQueries) = meta_queries_suite;
    let _: fn(&dyn speedyspec_wp_query_contracts::DateQueries, &dyn Fn() -> Vec<String>) =
        date_queries_suite;
    let _: fn(&dyn speedyspec_wp_query_contracts::QueryParser) = query_parser_suite;
    type Factory = dyn Fn(&[(&str, Reply)]) -> Box<dyn QueryRunner>;
    let _: fn(&Factory) = query_runner_suite;
    type LoopFactory = dyn Fn(&LoopWorld) -> LoopUnderTest;
    let _: fn(&LoopFactory) = query_loop_suite;
}
