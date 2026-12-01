//! The public surface: defaults that match WordPress and traits that can be bound as objects.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;
use speedyspec_wp_query_contracts::{
    COMMENTS, ClauseSql, Clauses, Comments, DateParser, DateQueries, DateQueryState, Escaper,
    Formatting, Globals, HookRegistry, LINKS, Links, MenuItems, MetaQueries, MetaQueryState,
    MetaTables, Notices, ObjectStrings, ObjectValues, PostData, PostMimeTypes, PostObjects,
    QUERY_CONDITIONALS, QUERY_LOOP, QUERY_PARSER, QUERY_RUNNER, QueryClock, QueryConditionals,
    QueryError, QueryLoop, QueryParser, QueryRunner, QueryState, Random, Request, Responses,
    RewriteRules, SqlText, TAX_QUERY, TERMS, TaxQuery, Terms, Translator, USERS, Users,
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
    fn _ql(_: &dyn QueryLoop) {}
    fn _qn(_: &dyn QueryConditionals) {}
    fn _gl(_: &dyn Globals) {}
    fn _lk(_: &dyn Links) {}
    fn _rw(_: &dyn RewriteRules) {}
    fn _rs(_: &dyn Responses) {}
    fn _rn(_: &dyn Random) {}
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

#[test]
fn the_loop_keys_are_wordpress_namespaced() {
    assert_eq!(QUERY_LOOP, "SpeedySpec\\WpQuery\\QueryLoop");
    assert_eq!(QUERY_CONDITIONALS, "SpeedySpec\\WpQuery\\QueryConditionals");
    assert_eq!(LINKS, "SpeedySpec\\WpQuery\\Links");
}

/// `generate_postdata()`'s `compact()` (class-wp-query.php L5039): its nine names in RC2's order, each value as
/// the field holds it.
#[test]
fn postdata_compact_key_order() {
    assert_eq!(
        PostData::KEYS,
        [
            "id",
            "authordata",
            "currentday",
            "currentmonth",
            "page",
            "pages",
            "multipage",
            "more",
            "numpages"
        ]
    );
    let pages = PhpValue::Array(vec![
        (PhpKey::Int(0), text("A")),
        (PhpKey::Int(1), text("B")),
    ]);
    let data = PostData {
        id: 5,
        authordata: PhpValue::Bool(false),
        currentday: text("30.11.26"),
        currentmonth: text("11"),
        page: PhpValue::Int(2),
        pages: pages.clone(),
        multipage: 1,
        more: 1,
        numpages: 2,
    };
    assert_eq!(
        data.compact(),
        PhpValue::Array(vec![
            (key("id"), PhpValue::Int(5)),
            (key("authordata"), PhpValue::Bool(false)),
            (key("currentday"), text("30.11.26")),
            (key("currentmonth"), text("11")),
            (key("page"), PhpValue::Int(2)),
            (key("pages"), pages),
            (key("multipage"), PhpValue::Int(1)),
            (key("more"), PhpValue::Int(1)),
            (key("numpages"), PhpValue::Int(2)),
        ])
    );
}

/// Phase 3's ports, each written with only the methods 0.2.1 had (required ones, as 0.2.1 required them).
struct Phase3;

impl PostObjects for Phase3 {
    fn page_by_path(&self, _: &PhpValue, _: &[u8]) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Null)
    }
    fn get_post(&self, _: &PhpValue) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Null)
    }
    fn post_type_object(&self, _: &PhpValue) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Null)
    }
    fn posts_from(&self, posts: &[PhpValue]) -> Result<Vec<PhpValue>, QueryError> {
        Ok(posts.to_vec())
    }
    fn update_post_caches(
        &self,
        _: &PhpValue,
        _: &PhpValue,
        _: bool,
        _: bool,
    ) -> Result<(), QueryError> {
        Ok(())
    }
}

impl Request for Phase3 {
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
    fn using_ext_object_cache(&self) -> Result<bool, QueryError> {
        Ok(false)
    }
}

impl HookRegistry for Phase3 {
    fn remove_all_filters(&self, _: &[u8]) -> Result<(), QueryError> {
        Ok(())
    }
}

impl Terms for Phase3 {
    fn get_term(&self, _: &PhpValue, _: &[u8]) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Null)
    }
    fn get_term_by(&self, _: &PhpValue, _: &PhpValue, _: &[u8]) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Bool(false))
    }
    fn sanitize_term_slug(&self, value: &PhpValue, _: &[u8]) -> Result<PhpValue, QueryError> {
        Ok(value.clone())
    }
    fn make_cat_compat(&self, term: &PhpValue) -> Result<PhpValue, QueryError> {
        Ok(term.clone())
    }
    fn taxonomies_for_attachments(&self) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Array(Vec::new()))
    }
    fn object_taxonomies(&self, _: &PhpValue) -> Result<PhpValue, QueryError> {
        Ok(PhpValue::Array(Vec::new()))
    }
}

impl ObjectValues for Phase3 {
    fn property(&self, _: &PhpValue, _: &[u8]) -> Result<Option<PhpValue>, QueryError> {
        Ok(None)
    }
    fn instance_of(&self, _: &PhpValue, _: &str) -> bool {
        false
    }
    fn serialize(&self, _: &PhpValue) -> Result<Vec<u8>, QueryError> {
        Ok(Vec::new())
    }
    fn count_of(&self, _: &PhpValue) -> Result<Option<i64>, QueryError> {
        Ok(None)
    }
}

/// A port written against 0.2.1, with none of 0.2.2's provided methods, compiles and runs.
#[test]
fn phase_3_implementors_still_compile() {
    let posts: Box<dyn PostObjects> = Box::new(Phase3);
    assert_eq!(
        posts.posts_from(&[PhpValue::Int(1)]).unwrap(),
        vec![PhpValue::Int(1)]
    );
    let request: Box<dyn Request> = Box::new(Phase3);
    assert!(!request.using_ext_object_cache().unwrap());
    let hooks: Box<dyn HookRegistry> = Box::new(Phase3);
    hooks.remove_all_filters(b"posts_where").unwrap();
    let terms: Box<dyn Terms> = Box::new(Phase3);
    assert_eq!(
        terms.get_term(&PhpValue::Int(1), b"category").unwrap(),
        PhpValue::Null
    );
    let objects: Box<dyn ObjectValues> = Box::new(Phase3);
    assert_eq!(objects.count_of(&PhpValue::Null).unwrap(), None);
}

fn list(values: Vec<PhpValue>) -> PhpValue {
    PhpValue::Array(
        values
            .into_iter()
            .enumerate()
            .map(|(i, v)| (PhpKey::Int(i as i64), v))
            .collect(),
    )
}

/// 0.2.2's provided methods answer neutral on a port written for 0.2.1.
#[test]
fn loop_provided_methods_answer_neutral() {
    let posts = list(vec![PhpValue::Int(3)]);
    Phase3.update_post_author_caches(&posts).unwrap();
    Phase3.update_post_cache(&posts).unwrap();
    assert_eq!(
        Phase3.page_children(&PhpValue::Int(3), &posts).unwrap(),
        PhpValue::Array(Vec::new())
    );
    assert_eq!(Phase3.request_method(), None);
    assert_eq!(Phase3.default_feed().unwrap(), text("rss2"));
    assert_eq!(Phase3.query_current_filter(), PhpValue::Bool(false));
    assert_eq!(Phase3.query_current_action(), PhpValue::Bool(false));
    assert!(Phase3.taxonomy_names().unwrap().is_empty());
}

/// The offset defaults: a plain array as PHP's `[]` reads, tests and writes it; PHP's own errors for a plain
/// object or a scalar; `Type` for a live object and a string, which only PHP can address.
#[test]
fn offset_provided_methods_answer_for_plain_arrays() {
    let array = PhpValue::Array(vec![
        (key("a"), PhpValue::Int(1)),
        (PhpKey::Int(5), text("five")),
        (key("n"), PhpValue::Null),
    ]);
    // `$a['a']`, `$a['5']` (an integer-like key is the int), `$a[5.7]` (truncated), a missing key and a null entry.
    assert_eq!(
        Phase3.offset_get(&array, &text("a")).unwrap(),
        PhpValue::Int(1)
    );
    assert_eq!(Phase3.offset_get(&array, &text("5")).unwrap(), text("five"));
    assert_eq!(
        Phase3.offset_get(&array, &PhpValue::Float(5.7)).unwrap(),
        text("five")
    );
    assert_eq!(
        Phase3.offset_get(&array, &text("x")).unwrap(),
        PhpValue::Null
    );
    assert_eq!(
        Phase3.offset_get(&array, &text("n")).unwrap(),
        PhpValue::Null
    );
    // isset(): set and not null.
    assert!(Phase3.offset_exists(&array, &text("a")).unwrap());
    assert!(Phase3.offset_exists(&array, &PhpValue::Int(5)).unwrap());
    assert!(!Phase3.offset_exists(&array, &text("n")).unwrap());
    assert!(!Phase3.offset_exists(&array, &text("x")).unwrap());
    // `$a[ $k ] = $v`: in place where the key is set, else appended.
    let mut written = array.clone();
    Phase3
        .offset_set(&mut written, &text("a"), PhpValue::Int(2))
        .unwrap();
    Phase3
        .offset_set(&mut written, &PhpValue::Bool(true), text("one"))
        .unwrap();
    assert_eq!(
        written,
        PhpValue::Array(vec![
            (key("a"), PhpValue::Int(2)),
            (PhpKey::Int(5), text("five")),
            (key("n"), PhpValue::Null),
            (PhpKey::Int(1), text("one")),
        ])
    );
    // An array key is PHP's TypeError.
    match Phase3.offset_get(&array, &list(vec![])) {
        Err(QueryError::Type(message)) => {
            assert_eq!(message, "Cannot access offset of type array on array")
        }
        other => panic!("PHP's TypeError, not {other:?}"),
    }
    match Phase3.offset_exists(&array, &list(vec![])) {
        Err(QueryError::Type(message)) => {
            assert_eq!(
                message,
                "Cannot access offset of type array in isset or empty"
            )
        }
        other => panic!("PHP's TypeError, not {other:?}"),
    }
    // null and scalars: reads are null, isset() false; a write to null makes an array, to an int is PHP's Error.
    assert_eq!(
        Phase3.offset_get(&PhpValue::Null, &text("a")).unwrap(),
        PhpValue::Null
    );
    assert!(!Phase3.offset_exists(&PhpValue::Int(5), &text("a")).unwrap());
    let mut null = PhpValue::Null;
    Phase3
        .offset_set(&mut null, &text("a"), PhpValue::Int(1))
        .unwrap();
    assert_eq!(null, PhpValue::Array(vec![(key("a"), PhpValue::Int(1))]));
    let mut int = PhpValue::Int(5);
    match Phase3.offset_set(&mut int, &text("a"), PhpValue::Int(1)) {
        Err(QueryError::Thrown { class, message }) => {
            assert_eq!(class, "Error");
            assert_eq!(message, "Cannot use a scalar value as an array");
        }
        other => panic!("PHP's Error, not {other:?}"),
    }
    // A plain object implements no ArrayAccess: PHP's Error.
    let object = PhpValue::Object {
        class: "stdClass".into(),
        properties: vec![],
    };
    match Phase3.offset_get(&object, &text("a")) {
        Err(QueryError::Thrown { class, message }) => {
            assert_eq!(class, "Error");
            assert_eq!(message, "Cannot use object of type stdClass as array");
        }
        other => panic!("PHP's Error, not {other:?}"),
    }
    // A live object only PHP can address, as set_property() says.
    let mut live = PhpValue::Custom {
        class: "ArrayObject".into(),
        data: b"\0live".to_vec(),
    };
    assert!(matches!(
        Phase3.offset_get(&live, &text("a")),
        Err(QueryError::Type(_))
    ));
    assert!(matches!(
        Phase3.offset_exists(&live, &text("a")),
        Err(QueryError::Type(_))
    ));
    assert!(matches!(
        Phase3.offset_set(&mut live, &text("a"), PhpValue::Int(1)),
        Err(QueryError::Type(_))
    ));
}

/// The string offsets, as PHP 8.5.12's CLI gives them for `"abc"` (and `""` where noted).
#[test]
fn offset_provided_methods_follow_php_string_offsets() {
    let abc = text("abc");
    let f = PhpValue::Float;
    // Reads: "" outside the string; Ok for the keys PHP takes (some with a warning), Type for the rest.
    for (key, read) in [
        (PhpValue::Int(0), "a"),
        (PhpValue::Int(2), "c"),
        (PhpValue::Int(3), ""),
        (PhpValue::Int(-1), "c"),
        (PhpValue::Int(-3), "a"),
        (PhpValue::Int(-4), ""),
        (PhpValue::Int(i64::MIN), ""),
        (text("1"), "b"),
        (text("-1"), "c"),
        (text(" 1"), "b"),
        (text("1 "), "b"),
        (text("\n1"), "b"),
        (text("01"), "b"),
        (text("+1"), "b"),
        (text("-0"), "a"),
        (text("00000000000000000000001"), "b"),
        (text("1x"), "b"),
        (text("0x1"), "a"),
        (text("1 2"), "b"),
        (text("1e"), "b"),
        (text("9223372036854775807"), ""),
        (f(1.7), "b"),
        (f(-1.5), "c"),
        (f(f64::NAN), "a"),
        (f(1e20), ""),
        (PhpValue::Bool(true), "b"),
        (PhpValue::Bool(false), "a"),
        (PhpValue::Null, "a"),
    ] {
        assert_eq!(
            Phase3.offset_get(&abc, &key).unwrap(),
            text(read),
            "{key:?}"
        );
    }
    assert_eq!(
        Phase3.offset_get(&text(""), &PhpValue::Int(0)).unwrap(),
        text("")
    );
    for key in [
        "x",
        "",
        " ",
        "1.5",
        "1.",
        ".5",
        "1e0",
        "1e5x",
        "1.5x",
        "-",
        "--1",
        "99999999999999999999",
        "9223372036854775808",
    ] {
        match Phase3.offset_get(&abc, &text(key)) {
            Err(QueryError::Type(message)) => {
                assert_eq!(
                    message, "Cannot access offset of type string on string",
                    "{key:?}"
                )
            }
            other => panic!("PHP's TypeError for {key:?}, not {other:?}"),
        }
    }
    let object = PhpValue::Object {
        class: "stdClass".into(),
        properties: vec![],
    };
    for (key, ty) in [(list(vec![]), "array"), (object.clone(), "stdClass")] {
        match Phase3.offset_get(&abc, &key) {
            Err(QueryError::Type(message)) => {
                assert_eq!(
                    message,
                    format!("Cannot access offset of type {ty} on string")
                )
            }
            other => panic!("PHP's TypeError, not {other:?}"),
        }
    }

    // isset(): inside the string, for a whole integer string only; never an error.
    for (key, set) in [
        (PhpValue::Int(0), true),
        (PhpValue::Int(3), false),
        (PhpValue::Int(-3), true),
        (PhpValue::Int(-4), false),
        (text("1"), true),
        (text(" -1"), true),
        (text("1\u{b}"), true),
        (text("01"), true),
        (text("1x"), false),
        (text("1 x"), false),
        (text("x"), false),
        (text("1.5"), false),
        (text("9223372036854775807"), false),
        (f(1.7), true),
        (f(f64::NAN), true),
        (f(1e20), false),
        (PhpValue::Bool(false), true),
        (PhpValue::Null, true),
        (list(vec![]), false),
        (object.clone(), false),
    ] {
        assert_eq!(Phase3.offset_exists(&abc, &key).unwrap(), set, "{key:?}");
    }
    assert!(!Phase3.offset_exists(&text(""), &PhpValue::Int(0)).unwrap());

    // Writes: the first byte of (string) $value; spaces pad past the end; before the start nothing changes.
    let write = |target: &str, key: PhpValue, value: PhpValue| {
        let mut target = text(target);
        Phase3.offset_set(&mut target, &key, value).map(|()| target)
    };
    for (target, key, value, written) in [
        ("abc", PhpValue::Int(0), text("z"), "zbc"),
        ("abc", PhpValue::Int(3), text("z"), "abcz"),
        ("abc", PhpValue::Int(5), text("z"), "abc  z"),
        ("abc", PhpValue::Int(-1), text("z"), "abz"),
        ("abc", PhpValue::Int(-4), text("z"), "abc"),
        ("abc", text("1x"), text("z"), "azc"),
        ("abc", text(" 1"), text("z"), "azc"),
        ("abc", f(1.7), text("z"), "azc"),
        ("abc", PhpValue::Null, text("z"), "zbc"),
        ("", PhpValue::Int(0), text("z"), "z"),
        ("", PhpValue::Int(2), text("z"), "  z"),
        ("abc", PhpValue::Int(1), text("yz"), "ayc"),
        ("abc", PhpValue::Int(1), PhpValue::Int(5), "a5c"),
        ("abc", PhpValue::Int(1), f(1.5), "a1c"),
        ("abc", PhpValue::Int(1), PhpValue::Bool(true), "a1c"),
        ("abc", PhpValue::Int(1), list(vec![]), "aAc"),
    ] {
        assert_eq!(
            write(target, key.clone(), value.clone()).unwrap(),
            text(written),
            "{key:?} {value:?}"
        );
    }
    for value in [text(""), PhpValue::Bool(false), PhpValue::Null] {
        match write("abc", PhpValue::Int(1), value) {
            Err(QueryError::Thrown { class, message }) => {
                assert_eq!(class, "Error");
                assert_eq!(message, "Cannot assign an empty string to a string offset");
            }
            other => panic!("PHP's Error, not {other:?}"),
        }
    }
    match write("abc", PhpValue::Int(1), object.clone()) {
        Err(QueryError::Thrown { class, message }) => {
            assert_eq!(class, "Error");
            assert_eq!(
                message,
                "Object of class stdClass could not be converted to string"
            );
        }
        other => panic!("PHP's Error, not {other:?}"),
    }
    for key in [text("x"), text("1.5"), list(vec![])] {
        assert!(matches!(
            write("abc", key, text("z")),
            Err(QueryError::Type(_))
        ));
    }
    // A pad PHP's memory limit refuses is an error, not an allocation.
    assert!(matches!(
        write("abc", PhpValue::Int(i64::MAX), text("z")),
        Err(QueryError::Type(_))
    ));
}
