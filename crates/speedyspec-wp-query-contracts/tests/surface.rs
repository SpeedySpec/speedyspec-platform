//! The public surface: defaults that match WordPress and traits that can be bound as objects.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_query_contracts::{
    ClauseSql, DateParser, DateQueries, DateQueryState, Escaper, MetaQueries, MetaQueryState,
    MetaTables, Notices, ObjectStrings, QueryError,
};

#[test]
fn default_states_match_wordpress() {
    let text = |s: &str| PhpValue::Str(s.as_bytes().to_vec());
    let date = DateQueryState::default();
    assert_eq!(date.relation, text("AND"));
    assert_eq!(date.column, text("post_date"));
    assert_eq!(date.compare, text("="));
    let keys = [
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
    ];
    assert_eq!(
        date.time_keys,
        PhpValue::Array(
            keys.iter()
                .enumerate()
                .map(|(i, k)| (PhpKey::Int(i as i64), text(k)))
                .collect()
        )
    );
    let meta = MetaQueryState::default();
    assert_eq!(meta.relation, PhpValue::Null);
    assert_eq!(meta.has_or_relation, PhpValue::Bool(false));
    assert_eq!(meta.table_aliases, PhpValue::Array(Vec::new()));
}

#[test]
fn traits_are_object_safe() {
    fn _m(_: &dyn MetaQueries) {}
    fn _d(_: &dyn DateQueries) {}
    fn _p(_: &dyn DateParser) {}
    fn _n(_: &dyn Notices) {}
    fn _t(_: &dyn MetaTables) {}
    fn _e(_: &dyn Escaper) {}
    fn _o(_: &dyn ObjectStrings) {}
}

#[test]
fn the_error_displays_and_is_an_error() {
    let e: Box<dyn std::error::Error> = Box::new(QueryError::Database("gone".into()));
    assert_eq!(e.to_string(), "the database failed: gone");
    let e = QueryError::Options("no row".into());
    assert_eq!(e.to_string(), "the options API failed: no row");
    let e = QueryError::Thrown {
        class: "Error".into(),
        message: "Cannot use a scalar value as an array".into(),
    };
    assert_eq!(
        e.to_string(),
        "Error: Cannot use a scalar value as an array"
    );
}

#[test]
fn a_clause_sql_holds_arrays_of_fragments() {
    let sql = ClauseSql {
        join: vec!["INNER JOIN wp_postmeta ON ( wp_posts.ID = wp_postmeta.post_id )".into()],
        where_: vec![
            "wp_postmeta.meta_key = 'a'".into(),
            "wp_postmeta.meta_value = 'b'".into(),
        ],
    };
    assert_eq!(sql.join.len(), 1);
    assert_eq!(sql.where_.len(), 2);
    assert_eq!(
        ClauseSql::default(),
        ClauseSql {
            join: vec![],
            where_: vec![]
        }
    );
}
