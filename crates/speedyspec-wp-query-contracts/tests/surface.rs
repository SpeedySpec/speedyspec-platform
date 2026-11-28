//! The public surface: defaults that match WordPress and traits that can be bound as objects.

use speedyspec_wp_query_contracts::{
    DateParser, DateQueries, DateQueryState, MetaQueries, MetaQueryState, Notices, QueryError,
};

#[test]
fn default_states_match_wordpress() {
    let date = DateQueryState::default();
    assert_eq!(date.relation, "AND");
    assert_eq!(date.column, "post_date");
    assert_eq!(date.compare, "=");
    assert_eq!(
        date.time_keys,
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
            "second"
        ]
    );
    let meta = MetaQueryState::default();
    assert_eq!(meta.relation, None);
    assert!(!meta.has_or_relation);
}

#[test]
fn traits_are_object_safe() {
    fn _m(_: &dyn MetaQueries) {}
    fn _d(_: &dyn DateQueries) {}
    fn _p(_: &dyn DateParser) {}
    fn _n(_: &dyn Notices) {}
}

#[test]
fn the_error_displays_and_is_an_error() {
    let e: Box<dyn std::error::Error> = Box::new(QueryError::Database("gone".into()));
    assert_eq!(e.to_string(), "the database failed: gone");
}
