//! The public surface: defaults that match WordPress and traits that can be bound as objects.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;
use speedyspec_wp_query_contracts::{
    COMMENTS, ClauseSql, Clauses, Comments, DateParser, DateQueries, DateQueryState, Escaper,
    Formatting, HookRegistry, MenuItems, MetaQueries, MetaQueryState, MetaTables, Notices,
    ObjectStrings, ObjectValues, PostMimeTypes, PostObjects, QUERY_PARSER, QUERY_RUNNER,
    QueryClock, QueryError, QueryParser, QueryRunner, QueryState, Request, SqlText, TAX_QUERY,
    TERMS, TaxQuery, Terms, Translator, USERS, Users,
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
    fn _qr(_: &dyn QueryRunner) {}
    fn _cm(_: &dyn Comments) {}
    fn _mi(_: &dyn MenuItems) {}
    fn _mt(_: &dyn PostMimeTypes) {}
    fn _sq(_: &dyn SqlText) {}
    fn _qc(_: &dyn QueryClock) {}
    fn _hr(_: &dyn HookRegistry) {}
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

fn text(s: &str) -> PhpValue {
    PhpValue::Str(s.as_bytes().to_vec())
}

fn key(s: &str) -> PhpKey {
    PhpKey::Str(s.as_bytes().to_vec())
}

#[test]
fn clauses_compact_extract_round_trip() {
    assert_eq!(
        Clauses::PIECES,
        [
            "where", "groupby", "join", "orderby", "distinct", "fields", "limits"
        ]
    );
    let clauses = Clauses {
        r#where: text(" AND wp_posts.ID = 5"),
        groupby: text(""),
        join: text(""),
        orderby: text("wp_posts.post_date DESC"),
        distinct: text(""),
        fields: text("wp_posts.*"),
        limits: text("LIMIT 0, 10"),
    };
    let compact = clauses.compact();
    let PhpValue::Array(items) = &compact else {
        panic!("compact() is an array");
    };
    let names: Vec<&PhpKey> = items.iter().map(|(k, _)| k).collect();
    let pieces: Vec<PhpKey> = Clauses::PIECES.iter().map(|p| key(p)).collect();
    assert_eq!(names, pieces.iter().collect::<Vec<_>>());
    assert_eq!(Clauses::extract(&compact), clauses);

    // `$clauses['limits'] ?? ''`: a missing piece is '', a null one too; a non-string piece is kept as given.
    let filtered = PhpValue::Array(vec![
        (
            key("where"),
            PhpValue::Array(vec![(PhpKey::Int(0), text("x"))]),
        ),
        (key("join"), PhpValue::Int(7)),
        (key("orderby"), PhpValue::Null),
        (PhpKey::Int(0), text("ignored")),
    ]);
    let extracted = Clauses::extract(&filtered);
    assert_eq!(
        extracted.r#where,
        PhpValue::Array(vec![(PhpKey::Int(0), text("x"))])
    );
    assert_eq!(extracted.join, PhpValue::Int(7));
    assert_eq!(extracted.orderby, text(""));
    assert_eq!(extracted.limits, text(""));
    assert_eq!(extracted.groupby, text(""));
    assert_eq!(Clauses::extract(&PhpValue::Null).limits, text(""));
}

#[test]
fn the_run_keys_are_wordpress_namespaced() {
    assert_eq!(QUERY_RUNNER, "SpeedySpec\\WpQuery\\QueryRunner");
    assert_eq!(COMMENTS, "SpeedySpec\\WpQuery\\Comments");
}

/// Phase 2's ports, each written with only the methods 0.2.0 required.
struct Phase2;

impl PostObjects for Phase2 {
    fn page_by_path(&self, _: &PhpValue, _: &[u8]) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Null)
    }
    fn get_post(&self, post: &PhpValue) -> Result<PhpValue, QueryError> {
        Ok(match post {
            PhpValue::Int(id) => PhpValue::Object {
                class: "WP_Post".into(),
                properties: vec![(key("ID"), PhpValue::Int(*id))],
            },
            _ => PhpValue::Null,
        })
    }
    fn post_type_object(&self, _: &PhpValue) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Null)
    }
}

impl ObjectValues for Phase2 {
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

impl Notices for Phase2 {
    fn doing_it_wrong(&self, _: &str, _: &[u8], _: &str) {}
}

impl Request for Phase2 {
    fn is_admin(&self) -> Result<bool, QueryError> {
        Ok(false)
    }
    fn is_serving_rest_request(&self) -> Result<bool, QueryError> {
        Ok(false)
    }
    fn get_param_is_empty(&self, _: &[u8]) -> bool {
        true
    }
    fn is_main_query(&self, _: &HookValue) -> bool {
        false
    }
}

/// A port written against 0.2.0, with none of 0.2.1's provided methods, compiles and runs.
#[test]
fn phase_2_implementors_still_compile() {
    let posts: Box<dyn PostObjects> = Box::new(Phase2);
    assert_eq!(
        posts.get_post(&PhpValue::Str(Vec::new())).unwrap(),
        PhpValue::Null
    );
    let objects: Box<dyn ObjectValues> = Box::new(Phase2);
    assert!(!objects.instance_of(&PhpValue::Null, "WP_Post"));
    let notices: Box<dyn Notices> = Box::new(Phase2);
    notices.doing_it_wrong("WP_Query", b"", "6.0.0");
    let request: Box<dyn Request> = Box::new(Phase2);
    assert!(request.get_param_is_empty(b"preview"));
    assert!(!request.is_main_query(&HookValue::Null));
}

#[test]
fn provided_methods_answer_neutral() {
    let posts = [PhpValue::Int(3), text("x")];
    assert_eq!(
        Phase2.posts_from(&posts).unwrap(),
        vec![
            PhpValue::Object {
                class: "WP_Post".into(),
                properties: vec![(key("ID"), PhpValue::Int(3))],
            },
            PhpValue::Null,
        ],
        "posts_from() maps get_post()"
    );
    assert_eq!(
        Phase2.post_status(&posts[0]).unwrap(),
        PhpValue::Bool(false)
    );
    Phase2.prime_post_caches(&posts, true, true).unwrap();
    Phase2.prime_parent_id_caches(&posts).unwrap();
    Phase2
        .update_post_caches(&PhpValue::Array(Vec::new()), &text("post"), true, false)
        .unwrap();
    Phase2
        .queue_term_meta_lazyload(&PhpValue::Array(Vec::new()))
        .unwrap();
    Phase2
        .query_deprecated_argument("WP_Query", "3.1.0", b"caller_get_posts")
        .unwrap();
    Phase2
        .query_deprecated_function("WP_Query::lazyload_term_meta", "4.5.0", b"")
        .unwrap();
    assert!(!Phase2.using_ext_object_cache().unwrap());

    // set_property() writes a plain object in place: an existing property where it is, a new one at the end.
    let mut row = PhpValue::Object {
        class: "stdClass".into(),
        properties: vec![(key("ID"), text("3")), (key("post_parent"), text("0"))],
    };
    Phase2
        .set_property(&mut row, b"ID", PhpValue::Int(3))
        .unwrap();
    Phase2
        .set_property(&mut row, b"filter", text("raw"))
        .unwrap();
    assert_eq!(
        row,
        PhpValue::Object {
            class: "stdClass".into(),
            properties: vec![
                (key("ID"), PhpValue::Int(3)),
                (key("post_parent"), text("0")),
                (key("filter"), text("raw")),
            ],
        }
    );
    // A live object only PHP can write; a non-object is PHP's own Error.
    let mut live = PhpValue::Custom {
        class: "WP_Post".into(),
        data: b"\0live".to_vec(),
    };
    assert!(matches!(
        Phase2.set_property(&mut live, b"ID", PhpValue::Int(1)),
        Err(QueryError::Type(_))
    ));
    let mut null = PhpValue::Null;
    match Phase2.set_property(&mut null, b"ID", PhpValue::Int(1)) {
        Err(QueryError::Thrown { class, message }) => {
            assert_eq!(class, "Error");
            assert_eq!(message, "Attempt to assign property \"ID\" on null");
        }
        other => panic!("PHP's Error, not {other:?}"),
    }
    let mut no = PhpValue::Bool(false);
    match Phase2.set_property(&mut no, b"ID", PhpValue::Int(1)) {
        Err(QueryError::Thrown { message, .. }) => {
            assert_eq!(message, "Attempt to assign property \"ID\" on false");
        }
        other => panic!("PHP's Error, not {other:?}"),
    }
}
