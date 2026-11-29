//! The public surface: defaults that match WordPress and traits that can be bound as objects.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_query_contracts::{
    ClauseSql, DateParser, DateQueries, DateQueryState, Escaper, Formatting, MetaQueries,
    MetaQueryState, MetaTables, Notices, ObjectStrings, ObjectValues, PostObjects, QUERY_PARSER,
    QueryError, QueryParser, QueryState, Request, TAX_QUERY, TERMS, TaxQuery, Terms, Translator,
    USERS, Users,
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

#[test]
fn default_query_state_matches_wordpress() {
    let st = QueryState::default();
    let null = Some(PhpValue::Null);
    let int = |n: i64| Some(PhpValue::Int(n));
    let bool = |b: bool| Some(PhpValue::Bool(b));
    let list = |items: &[&str]| {
        Some(PhpValue::Array(
            items
                .iter()
                .enumerate()
                .map(|(i, s)| (PhpKey::Int(i as i64), PhpValue::Str(s.as_bytes().to_vec())))
                .collect(),
        ))
    };

    for (name, slot) in [
        ("query", &st.query),
        ("tax_query", &st.tax_query),
        ("queried_object", &st.queried_object),
        ("queried_object_id", &st.queried_object_id),
        ("request", &st.request),
        ("posts", &st.posts),
        ("post", &st.post),
        ("comments", &st.comments),
        ("comment", &st.comment),
        ("stopwords", &st.stopwords),
    ] {
        assert_eq!(slot, &null, "{name}");
    }
    assert_eq!(st.query_vars, Some(PhpValue::Array(Vec::new())));
    assert_eq!(st.meta_query, bool(false));
    assert_eq!(st.date_query, bool(false));
    for (name, slot) in [
        ("post_count", &st.post_count),
        ("comment_count", &st.comment_count),
        ("found_posts", &st.found_posts),
        ("max_num_pages", &st.max_num_pages),
        ("max_num_comment_pages", &st.max_num_comment_pages),
    ] {
        assert_eq!(slot, &int(0), "{name}");
    }
    assert_eq!(st.current_post, int(-1));
    assert_eq!(st.current_comment, int(-1));
    assert_eq!(st.before_loop, bool(true));
    assert_eq!(st.in_the_loop, bool(false));
    assert_eq!(st.thumbnails_cached, bool(false));
    assert_eq!(st.allow_query_attachment_by_filename, bool(false));
    assert_eq!(st.query_vars_hash, bool(false));
    assert_eq!(st.query_vars_changed, bool(true));
    assert_eq!(
        st.compat_fields,
        list(&["query_vars_hash", "query_vars_changed"])
    );
    assert_eq!(
        st.compat_methods,
        list(&["init_query_flags", "parse_tax_query"])
    );
    assert_eq!(st.query_cache_key, Some(PhpValue::Str(Vec::new())));

    let f = &st.flags;
    for (name, slot) in [
        ("is_single", &f.is_single),
        ("is_preview", &f.is_preview),
        ("is_page", &f.is_page),
        ("is_archive", &f.is_archive),
        ("is_date", &f.is_date),
        ("is_year", &f.is_year),
        ("is_month", &f.is_month),
        ("is_day", &f.is_day),
        ("is_time", &f.is_time),
        ("is_author", &f.is_author),
        ("is_category", &f.is_category),
        ("is_tag", &f.is_tag),
        ("is_tax", &f.is_tax),
        ("is_search", &f.is_search),
        ("is_feed", &f.is_feed),
        ("is_comment_feed", &f.is_comment_feed),
        ("is_trackback", &f.is_trackback),
        ("is_home", &f.is_home),
        ("is_privacy_policy", &f.is_privacy_policy),
        ("is_404", &f.is_404),
        ("is_embed", &f.is_embed),
        ("is_paged", &f.is_paged),
        ("is_admin", &f.is_admin),
        ("is_attachment", &f.is_attachment),
        ("is_singular", &f.is_singular),
        ("is_robots", &f.is_robots),
        ("is_favicon", &f.is_favicon),
        ("is_posts_page", &f.is_posts_page),
        ("is_post_type_archive", &f.is_post_type_archive),
    ] {
        assert_eq!(slot, &bool(false), "{name}");
    }
    assert_eq!(f.is_sitemap, Some(false));
    assert_eq!(f.is_random, Some(false));
}

#[test]
fn new_traits_are_object_safe() {
    fn _p(_: &dyn QueryParser) {}
    fn _x(_: &dyn TaxQuery) {}
    fn _t(_: &dyn Terms) {}
    fn _u(_: &dyn Users) {}
    fn _o(_: &dyn PostObjects) {}
    fn _r(_: &dyn Request) {}
    fn _f(_: &dyn Formatting) {}
    fn _l(_: &dyn Translator) {}
    fn _v(_: &dyn ObjectValues) {}
}

#[test]
fn the_new_keys_are_wordpress_namespaced() {
    assert_eq!(QUERY_PARSER, "SpeedySpec\\WpQuery\\QueryParser");
    assert_eq!(TAX_QUERY, "SpeedySpec\\WpQuery\\TaxQuery");
    assert_eq!(TERMS, "SpeedySpec\\WpQuery\\Terms");
    assert_eq!(USERS, "SpeedySpec\\WpQuery\\Users");
}

/// An `ObjectValues` written with only its three required methods still compiles, and walks a live object as
/// the neutral answers say: `foreach` visits nothing, `reset()` is `false` and `(array)` is `array()`.
#[test]
fn live_object_walks_are_provided() {
    struct Required;
    impl ObjectValues for Required {
        fn property(&self, _: &PhpValue, _: &[u8]) -> Result<Option<PhpValue>, QueryError> {
            Ok(None)
        }
        fn instance_of(&self, _: &PhpValue, _: &str) -> bool {
            false
        }
        fn serialize(&self, _: &PhpValue) -> Result<Vec<u8>, QueryError> {
            Ok(Vec::new())
        }
    }
    let live = PhpValue::Custom {
        class: "A".into(),
        data: b"\0live".to_vec(),
    };
    assert!(Required.public_properties(&live).unwrap().is_empty());
    assert_eq!(
        Required.first_property(&live).unwrap(),
        PhpValue::Bool(false)
    );
    assert_eq!(
        Required.array_cast(&live).unwrap(),
        PhpValue::Array(Vec::new())
    );
}
