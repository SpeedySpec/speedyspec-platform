//! The `WP_Query` parse-side checks: WordPress 7.2-RC2's answers from the compat/query recordings, for a parser
//! built over the ports' neutral answers.

use std::fmt::Debug;

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use super::{a as assoc, ensure, l as list, s};
use crate::{QueryError, QueryFlags, QueryParser, QueryState};

/// `actual == expected`, or the check fails showing both.
fn same<T: PartialEq + Debug + ?Sized>(check: &str, actual: &T, expected: &T) {
    ensure(check, actual == expected, || {
        format!("{actual:?}, expected {expected:?}")
    });
}

/// A PHP array key as PHP stores a string key: canonical integers become int keys.
fn php_key(name: &str) -> PhpKey {
    match assoc(vec![(name, PhpValue::Null)]) {
        PhpValue::Array(mut items) => items.remove(0).0,
        _ => unreachable!(),
    }
}

/// The entries of an array; the check fails for anything else.
fn entries(value: &PhpValue) -> &[(PhpKey, PhpValue)] {
    ensure(
        "entries_of_array",
        matches!(value, PhpValue::Array(_)),
        || format!("not an array: {value:?}"),
    );
    match value {
        PhpValue::Array(items) => items,
        _ => &[],
    }
}

/// `$value[ $name ]` of an array, `None` where it is missing or `value` is not an array.
fn field<'a>(value: &'a PhpValue, name: &str) -> Option<&'a PhpValue> {
    let PhpValue::Array(items) = value else {
        return None;
    };
    let key = php_key(name);
    items.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
}

/// Runs every `WP_Query` parse-side check against `p`, panicking naming the failing check.
///
/// The parser is wired over the ports' neutral answers: nothing hooked, no taxonomy, term, post or user code
/// declared (`get_term()` null; `get_term_by()`, `get_user_by()` and `get_userdata()` false), nobody logged in,
/// no translation, an ASCII lowercase, not the main query and not a REST request, no options set
/// (`page_for_posts` unset), and a wpdb with the `wp_` prefix whose `prepare()` is WordPress's.
///
/// The cases are WordPress 7.2-RC2's answers from the `fill-get-set`, `errors`, `init-and-reparse`, `dates`,
/// `m-values`, `feeds-and-the-rest`, `author-values`, `p-values`, `robots-favicon-sitemap`,
/// `tax-vars-category-and-tag`, `search-*`, `orderby-*`, `odd-values`, `order` and `queried-*` scenarios.
pub fn query_parser_suite(p: &dyn QueryParser) {
    let on = || Some(PhpValue::Bool(true));
    let filled = |given: Vec<(&str, PhpValue)>| {
        let given = match assoc(given) {
            PhpValue::Array(items) => items,
            _ => unreachable!(),
        };
        let PhpValue::Array(defaults) = p.fill_query_vars(&PhpValue::Array(Vec::new())).unwrap()
        else {
            panic!("an array");
        };
        let rest = defaults
            .into_iter()
            .filter(|(k, _)| !given.iter().any(|(g, _)| g == k));
        PhpValue::Array(given.clone().into_iter().chain(rest).collect())
    };

    // fill_query_vars(): 52 vars, a null one filled in place, a set one kept (even false).
    let PhpValue::Array(empty) = p.fill_query_vars(&PhpValue::Array(Vec::new())).unwrap() else {
        panic!("an array");
    };
    same("fill_empty", &empty.len(), &52);
    same("fill_empty", &empty[0], &(php_key("error"), s("")));
    same(
        "fill_empty",
        &empty[51],
        &(php_key("search_columns"), list(vec![])),
    );
    let nulls = assoc(vec![
        ("p", PhpValue::Null),
        ("cat", PhpValue::Int(5)),
        ("post__in", PhpValue::Null),
    ]);
    same(
        "fill_nulls_in_place",
        &p.fill_query_vars(&nulls).unwrap(),
        &filled(vec![
            ("p", s("")),
            ("cat", PhpValue::Int(5)),
            ("post__in", list(vec![])),
        ]),
    );
    let kept = vec![("tag__in", s("6")), ("error", PhpValue::Bool(false))];
    same(
        "fill_keeps_set_values",
        &p.fill_query_vars(&assoc(kept.clone())).unwrap(),
        &filled(kept),
    );

    // get() and set().
    let holding = |vars: PhpValue| QueryState {
        query_vars: Some(vars),
        ..QueryState::default()
    };
    let get = |vars: PhpValue, var: &str, default: PhpValue| {
        p.get(&holding(vars), &s(var), &default).unwrap()
    };
    same(
        "get_set_var",
        &get(assoc(vec![("cat", s("5"))]), "cat", s("")),
        &s("5"),
    );
    same(
        "get_null_is_default",
        &get(assoc(vec![("cat", PhpValue::Null)]), "cat", s("d")),
        &s("d"),
    );
    same(
        "get_missing",
        &get(list(vec![]), "missing", list(vec![s("d")])),
        &list(vec![s("d")]),
    );
    let got = p.get(&holding(list(vec![])), &list(vec![]), &s(""));
    ensure(
        "get_array_key_type_error",
        matches!(&got, Err(QueryError::Type(m)) if m == "Cannot access offset of type array on array"),
        || format!("{got:?}"),
    );
    let mut state = holding(assoc(vec![("cat", s("5"))]));
    p.set(&mut state, &s("cat"), s("6")).unwrap();
    same(
        "set_replaces",
        &state.query_vars,
        &Some(assoc(vec![("cat", s("6"))])),
    );
    let mut state = holding(list(vec![]));
    p.set(&mut state, &s("new"), assoc(vec![("a", PhpValue::Int(1))]))
        .unwrap();
    same(
        "set_appends",
        &state.query_vars,
        &Some(assoc(vec![("new", assoc(vec![("a", PhpValue::Int(1))]))])),
    );

    // set_404(): every flag reset but is_feed, then is_404.
    let mut state = QueryState::default();
    p.set_404(&mut state, &HookValue::Null).unwrap();
    same(
        "set_404_fresh",
        &state.flags,
        &QueryFlags {
            is_404: on(),
            ..QueryFlags::default()
        },
    );
    let mut state = QueryState::default();
    state.flags.is_single = on();
    state.flags.is_feed = on();
    state.flags.is_comment_feed = on();
    state.flags.is_singular = on();
    p.set_404(&mut state, &HookValue::Null).unwrap();
    same(
        "set_404_keeps_feed",
        &state.flags,
        &QueryFlags {
            is_feed: on(),
            is_404: on(),
            ..QueryFlags::default()
        },
    );

    // init() unsets eight properties, resets the rest and keeps is_embed; init_query_flags() keeps it too.
    let mut state = QueryState {
        posts: Some(list(vec![])),
        query: Some(assoc(vec![("p", PhpValue::Int(1))])),
        queried_object: Some(s("x")),
        queried_object_id: Some(PhpValue::Int(3)),
        request: Some(s("SELECT 1")),
        post_count: Some(PhpValue::Int(4)),
        query_vars: Some(assoc(vec![("cat", s("5"))])),
        ..QueryState::default()
    };
    state.flags.is_embed = on();
    state.flags.is_404 = on();
    p.init(&mut state);
    let mut want = QueryState {
        posts: None,
        query: None,
        queried_object: None,
        queried_object_id: None,
        request: None,
        post: None,
        comments: None,
        comment: None,
        ..QueryState::default()
    };
    want.flags.is_embed = on();
    same("init_unsets_and_resets", &state, &want);
    let mut state = QueryState::default();
    state.flags.is_embed = on();
    state.flags.is_home = on();
    p.init_query_flags(&mut state);
    same(
        "init_query_flags_keeps_embed",
        &state.flags,
        &QueryFlags {
            is_embed: on(),
            ..QueryFlags::default()
        },
    );

    same(
        "not_the_main_query",
        &p.is_main_query(&HookValue::Null),
        &false,
    );

    parse_cases(p);
    search_cases(p);
    queried_cases(p);
}

/// The `get_queried_object()` and `get_queried_object_id()` cases of `query_parser_suite`, WordPress 7.2-RC2's
/// answers over the neutral ports, where no term, post, post type or user is found (`get_term()` null,
/// `get_term_by()`, `get_user_by()` and `get_userdata()` false) and `page_for_posts` is unset. The cache is
/// `isset( $this->queried_object )`, and the ID `queried_object_id ?? 0`.
fn queried_cases(p: &dyn QueryParser) {
    let on = || Some(PhpValue::Bool(true));
    let fresh = |set: &dyn Fn(&mut QueryState)| {
        let mut state = QueryState::default();
        p.init(&mut state);
        set(&mut state);
        state
    };
    let object = |class: &str, props: Vec<(&str, PhpValue)>| PhpValue::Object {
        class: class.into(),
        properties: match assoc(props) {
            PhpValue::Array(items) => items,
            _ => unreachable!(),
        },
    };
    let tax_query = |queried_terms: PhpValue| {
        Some(object(
            "WP_Tax_Query",
            vec![("queried_terms", queried_terms)],
        ))
    };
    // Both calls, as the recording makes them: the object, then the ID (and the state after).
    let both = |state: &mut QueryState| -> (PhpValue, PhpValue) {
        let object = p.get_queried_object(state).unwrap();
        (object, p.get_queried_object_id(state).unwrap())
    };
    let nothing = (PhpValue::Null, PhpValue::Int(0));

    // No query: null, and both slots set to null.
    let mut state = fresh(&|_| {});
    same("queried_nothing", &both(&mut state), &nothing);
    same(
        "queried_nothing_sets_null",
        &(state.queried_object, state.queried_object_id),
        &(Some(PhpValue::Null), Some(PhpValue::Null)),
    );

    // The cache: anything set but null is the answer, with the ID as it is.
    let post = object("WP_Post", vec![("ID", s("7"))]);
    let mut state = fresh(&|st| {
        st.queried_object = Some(s("junk"));
        st.queried_object_id = Some(PhpValue::Int(5));
    });
    same(
        "queried_cached",
        &both(&mut state),
        &(s("junk"), PhpValue::Int(5)),
    );
    let mut state = fresh(&|st| {
        st.queried_object = Some(assoc(vec![("ID", PhpValue::Int(1))]));
        st.queried_object_id = Some(PhpValue::Null);
    });
    same(
        "queried_cached_null_id_is_0",
        &both(&mut state),
        &(assoc(vec![("ID", PhpValue::Int(1))]), PhpValue::Int(0)),
    );
    let mut state = fresh(&|st| {
        st.flags.is_singular = on();
        st.post = Some(post.clone());
        st.queried_object = Some(PhpValue::Null);
        st.queried_object_id = Some(PhpValue::Int(99));
    });
    same(
        "queried_explicit_null_recomputes",
        &both(&mut state),
        &(post.clone(), PhpValue::Int(7)),
    );

    // Terms: nothing found.
    for (name, set) in [
        ("queried_cat", ("is_category", "cat", s("5"))),
        (
            "queried_category_name",
            ("is_category", "category_name", s("cat-a")),
        ),
        ("queried_tag_id", ("is_tag", "tag_id", s("6"))),
        ("queried_tag", ("is_tag", "tag", s("tag-a"))),
        ("queried_cat_empty", ("is_category", "cat", s("0"))),
    ] {
        let (flag, var, value) = set;
        let mut state = fresh(&|st| {
            match flag {
                "is_category" => st.flags.is_category = on(),
                _ => st.flags.is_tag = on(),
            }
            st.query_vars = Some(assoc(vec![(var, value.clone())]));
        });
        same(name, &both(&mut state), &nothing);
    }
    let mut state = fresh(&|st| st.flags.is_tax = on());
    same("queried_tax_without_tax_query", &both(&mut state), &nothing);
    let first_clause = |terms: PhpValue, field: &str| {
        assoc(vec![(
            "testtax",
            assoc(vec![("terms", terms), ("field", s(field))]),
        )])
    };
    for (name, queried_terms) in [
        (
            "queried_tax_term_id",
            first_clause(list(vec![PhpValue::Int(7)]), "term_id"),
        ),
        (
            "queried_tax_slug",
            first_clause(list(vec![s("tax-slug2")]), "slug"),
        ),
        ("queried_tax_no_terms", first_clause(list(vec![]), "slug")),
        (
            "queried_tax_string_clause",
            assoc(vec![("testtax", s("abc"))]),
        ),
        (
            "queried_tax_object_terms",
            first_clause(object("stdClass", vec![("a", s("x"))]), "slug"),
        ),
    ] {
        let mut state = fresh(&|st| {
            st.flags.is_tax = on();
            st.tax_query = tax_query(queried_terms.clone());
        });
        same(name, &both(&mut state), &nothing);
    }
    // PHP's errors: array_key_first() of a string, reset() of a string, and an offset of an object.
    for (name, queried_terms, error) in [
        (
            "queried_tax_terms_not_an_array",
            s("abc"),
            "array_key_first(): Argument #1 ($array) must be of type array, string given",
        ),
        (
            "queried_tax_terms_string",
            first_clause(s("abc"), "slug"),
            "reset(): Argument #1 ($array) must be of type array, string given",
        ),
    ] {
        let mut state = fresh(&|st| {
            st.flags.is_tax = on();
            st.tax_query = tax_query(queried_terms.clone());
        });
        let got = p.get_queried_object(&mut state);
        ensure(
            name,
            matches!(&got, Err(QueryError::Type(m)) if m == error),
            || format!("{got:?}"),
        );
    }
    let mut state = fresh(&|st| {
        st.flags.is_tax = on();
        st.tax_query = tax_query(assoc(vec![("testtax", object("stdClass", vec![]))]));
    });
    let got = p.get_queried_object(&mut state);
    ensure(
        "queried_tax_object_clause",
        matches!(&got, Err(QueryError::Thrown { class, message })
            if class == "Error" && message == "Cannot use object of type stdClass as array"),
        || format!("{got:?}"),
    );

    // Post types, the posts page and singular queries.
    for (name, post_type) in [
        ("queried_post_type", s("book")),
        ("queried_post_types", list(vec![s("post"), s("book")])),
        ("queried_post_types_empty", list(vec![])),
    ] {
        let mut state = fresh(&|st| {
            st.flags.is_post_type_archive = on();
            st.query_vars = Some(assoc(vec![("post_type", post_type.clone())]));
        });
        same(name, &both(&mut state), &nothing);
    }
    let mut state = fresh(&|st| st.flags.is_posts_page = on());
    same("queried_posts_page", &both(&mut state), &nothing);
    let mut state = fresh(&|st| {
        st.flags.is_singular = on();
        st.post = Some(post.clone());
    });
    same(
        "queried_singular_post",
        &both(&mut state),
        &(post.clone(), PhpValue::Int(7)),
    );
    let mut state = fresh(&|st| st.flags.is_singular = on());
    same("queried_singular_without_post", &both(&mut state), &nothing);
    let mut state = fresh(&|st| {
        st.flags.is_singular = on();
        st.post = Some(s("x"));
    });
    same(
        "queried_singular_not_an_object",
        &both(&mut state),
        &(s("x"), PhpValue::Int(0)),
    );

    // Authors: by ID the ID stays though no user is found; by name nothing.
    for (name, vars, id) in [
        ("queried_author_id", vec![("author", s("2"))], 2),
        ("queried_author_ids", vec![("author", s("2,3"))], 2),
        ("queried_author_negative", vec![("author", s("-2"))], -2),
        ("queried_author_name", vec![("author_name", s("user-a"))], 0),
        ("queried_author_zero", vec![("author", s("0"))], 0),
    ] {
        let mut state = fresh(&|st| {
            st.flags.is_author = on();
            st.query_vars = Some(assoc(vars.clone()));
        });
        same(
            name,
            &both(&mut state),
            &(PhpValue::Null, PhpValue::Int(id)),
        );
    }
}

/// The search, stopword, orderby and order cases of `query_parser_suite`, WordPress 7.2-RC2's answers (the
/// `search-sentence-and-exact`, `search-order`, `search-terms`, `search-stopwords`, `orderby-allowed-keys`,
/// `orderby-rand-and-unknown`, `odd-values` and `order` scenarios) over the neutral ports: nobody logged in, no
/// translation, an ASCII lowercase. The search is exact, so its SQL holds no placeholder escape.
fn search_cases(p: &dyn QueryParser) {
    // parse_order().
    same("parse_order_asc", &p.parse_order(&s("asc")), &"ASC");
    same("parse_order_asc", &p.parse_order(&s("Asc")), &"ASC");
    same("parse_order_padded", &p.parse_order(&s(" asc")), &"DESC");
    same(
        "parse_order_not_a_string",
        &p.parse_order(&list(vec![s("ASC")])),
        &"DESC",
    );
    same(
        "parse_order_not_a_string",
        &p.parse_order(&PhpValue::Null),
        &"DESC",
    );

    // parse_orderby() over a meta query without clauses.
    let mut state = QueryState {
        meta_query: Some(PhpValue::Object {
            class: "WP_Meta_Query".into(),
            properties: vec![(PhpKey::Str(b"clauses".to_vec()), list(vec![]))],
        }),
        ..QueryState::default()
    };
    let mut orderby = |value: PhpValue| p.parse_orderby(&mut state, &value).unwrap();
    same(
        "parse_orderby_post_column",
        &orderby(s("post_date")),
        &Some(b"wp_posts.post_date".to_vec()),
    );
    same(
        "parse_orderby_alias",
        &orderby(s("title")),
        &Some(b"wp_posts.post_title".to_vec()),
    );
    same(
        "parse_orderby_rand",
        &orderby(s("rand")),
        &Some(b"RAND()".to_vec()),
    );
    same(
        "parse_orderby_rand_seed",
        &orderby(s("rand(05)")),
        &Some(b"RAND(5)".to_vec()),
    );
    same("parse_orderby_unknown", &orderby(s("Title")), &None);
    same("parse_orderby_unknown", &orderby(PhpValue::Int(5)), &None);
    let got = p.parse_orderby(&mut QueryState::default(), &s("title"));
    ensure(
        "parse_orderby_without_meta_query",
        matches!(&got, Err(QueryError::Thrown { class, message }) if class == "Error"
            && message == "Call to a member function get_clauses() on false"),
        || format!("{got:?}"),
    );

    // get_search_stopwords(): the list, then the cached answer.
    let mut state = QueryState::default();
    let stopwords = p.get_search_stopwords(&mut state).unwrap();
    same("stopwords_default", &entries(&stopwords).len(), &29);
    same("stopwords_default", &entries(&stopwords)[0].1, &s("about"));
    same("stopwords_default", &entries(&stopwords)[28].1, &s("www"));
    same(
        "stopwords_default",
        &state.stopwords.as_ref(),
        &Some(&stopwords),
    );
    let mut state = QueryState {
        stopwords: Some(list(vec![s("x")])),
        ..QueryState::default()
    };
    same(
        "stopwords_cached",
        &p.get_search_stopwords(&mut state).unwrap(),
        &list(vec![s("x")]),
    );

    // parse_search_terms().
    let terms = list(
        [
            "\"foo\"",
            "\" spaced \"",
            "'quoted'",
            "a",
            "-",
            "The",
            "x",
            "9",
        ]
        .into_iter()
        .map(s)
        .collect(),
    );
    same(
        "search_terms_checked",
        &p.parse_search_terms(&mut QueryState::default(), &terms)
            .unwrap(),
        &list(vec![s("foo"), s(" spaced "), s("quoted"), s("9")]),
    );

    // parse_search(): an exact search, anonymous.
    let mut state = QueryState::default();
    let mut vars = assoc(vec![("s", s("foo bar")), ("exact", s("1"))]);
    let sql = p
        .parse_search(&mut state, &HookValue::Null, &mut vars)
        .unwrap();
    same(
        "parse_search_exact_anonymous",
        &String::from_utf8(sql).unwrap().as_str(),
        &" AND (((wp_posts.post_title LIKE 'foo') OR (wp_posts.post_excerpt LIKE 'foo') OR \
         (wp_posts.post_content LIKE 'foo')) AND ((wp_posts.post_title LIKE 'bar') OR \
         (wp_posts.post_excerpt LIKE 'bar') OR (wp_posts.post_content LIKE 'bar')))  AND \
         (wp_posts.post_password = '') ",
    );
    same(
        "parse_search_exact_anonymous",
        &vars,
        &assoc(vec![
            ("s", s("foo bar")),
            ("exact", s("1")),
            ("search_terms_count", PhpValue::Int(2)),
            ("search_terms", list(vec![s("foo"), s("bar")])),
            ("search_orderby_title", list(vec![])),
        ]),
    );

    // parse_search_order().
    let order = |vars: PhpValue| {
        String::from_utf8(p.parse_search_order(&QueryState::default(), &vars).unwrap()).unwrap()
    };
    same(
        "search_order_one_term",
        &order(assoc(vec![
            ("search_terms_count", PhpValue::Int(1)),
            ("search_orderby_title", list(vec![s("x")])),
            ("s", s("x")),
        ])),
        &"x DESC".to_string(),
    );
    same(
        "search_order_excluded_term",
        &order(assoc(vec![
            ("search_terms_count", s("2")),
            ("search_orderby_title", list(vec![s("x"), s("y")])),
            ("s", s("a\t-b")),
        ])),
        &"(CASE WHEN x AND y THEN 2 WHEN x OR y THEN 3 ELSE 6 END)".to_string(),
    );
}

/// The `parse_query()` and `parse_tax_query()` cases of `query_parser_suite`, WordPress 7.2-RC2's answers (the
/// `dates`, `m-values`, `feeds-and-the-rest`, `author-values`, `p-values`, `robots-favicon-sitemap` and
/// `tax-vars-category-and-tag` scenarios) over the neutral ports: no taxonomy API, so `tax_query` stays null and
/// no term flag is set.
fn parse_cases(p: &dyn QueryParser) {
    let parse = |query: Vec<(&str, PhpValue)>| {
        let mut state = QueryState::default();
        p.parse_query(&mut state, &HookValue::Null, &assoc(query))
            .unwrap();
        state
    };
    let on = || Some(PhpValue::Bool(true));
    let var =
        |state: &QueryState, name: &str| field(state.query_vars.as_ref().unwrap(), name).cloned();
    let only = |flags: QueryFlags| QueryFlags {
        is_random: Some(false),
        ..flags
    };

    let state = parse(vec![]);
    same(
        "parse_empty_is_home",
        &state.flags,
        &only(QueryFlags {
            is_home: on(),
            ..QueryFlags::default()
        }),
    );
    same("parse_empty_is_home", &state.query, &Some(list(vec![])));
    same(
        "parse_empty_is_home",
        &var(&state, "p"),
        &Some(PhpValue::Int(0)),
    );
    same(
        "parse_empty_is_home",
        &state.tax_query,
        &Some(PhpValue::Null),
    );
    ensure(
        "parse_empty_is_home",
        matches!(&state.query_vars_hash, Some(PhpValue::Str(h)) if h.len() == 32),
        || format!("{:?}", state.query_vars_hash),
    );
    same(
        "parse_empty_is_home",
        &state.query_vars_changed,
        &Some(PhpValue::Bool(false)),
    );

    let state = parse(vec![("year", s("2026"))]);
    same(
        "parse_year_archive",
        &state.flags,
        &only(QueryFlags {
            is_archive: on(),
            is_date: on(),
            is_year: on(),
            ..QueryFlags::default()
        }),
    );
    same(
        "parse_year_archive",
        &var(&state, "year"),
        &Some(PhpValue::Int(2026)),
    );

    let state = parse(vec![
        ("year", s("2026")),
        ("monthnum", s("02")),
        ("day", s("30")),
    ]);
    same(
        "parse_invalid_day_is_404",
        &state.flags,
        &only(QueryFlags {
            is_404: on(),
            ..QueryFlags::default()
        }),
    );
    same(
        "parse_invalid_day_is_404",
        &var(&state, "error"),
        &Some(s("404")),
    );

    let state = parse(vec![("m", s("2026-01"))]);
    same("parse_m_month", &var(&state, "m"), &Some(s("202601")));
    same(
        "parse_m_month",
        &state.flags,
        &only(QueryFlags {
            is_archive: on(),
            is_date: on(),
            is_month: on(),
            ..QueryFlags::default()
        }),
    );
    let state = parse(vec![("m", s("2026010112"))]);
    same("parse_m_time", &state.flags.is_time, &on());

    let state = parse(vec![("feed", s("comments-rss2"))]);
    same(
        "parse_comments_feed",
        &var(&state, "feed"),
        &Some(s("rss2")),
    );
    same(
        "parse_comments_feed",
        &var(&state, "withcomments"),
        &Some(PhpValue::Int(1)),
    );
    same(
        "parse_comments_feed",
        &state.flags,
        &only(QueryFlags {
            is_feed: on(),
            is_comment_feed: on(),
            ..QueryFlags::default()
        }),
    );

    let state = parse(vec![("paged", s("3"))]);
    same(
        "parse_paged_home",
        &state.flags,
        &only(QueryFlags {
            is_home: on(),
            is_paged: on(),
            ..QueryFlags::default()
        }),
    );

    let state = parse(vec![("author", s("2"))]);
    same(
        "parse_author_archive",
        &state.flags,
        &only(QueryFlags {
            is_archive: on(),
            is_author: on(),
            ..QueryFlags::default()
        }),
    );

    let state = parse(vec![("p", s("-1"))]);
    same(
        "parse_negative_p_is_404",
        &var(&state, "p"),
        &Some(PhpValue::Int(0)),
    );
    same(
        "parse_negative_p_is_404",
        &state.flags,
        &only(QueryFlags {
            is_404: on(),
            ..QueryFlags::default()
        }),
    );

    let state = parse(vec![("robots", s("1"))]);
    same(
        "parse_robots_is_not_home",
        &state.flags,
        &only(QueryFlags {
            is_robots: on(),
            ..QueryFlags::default()
        }),
    );

    let state = parse(vec![("cat", s("5"))]);
    same(
        "parse_cat_without_taxonomies",
        &state.flags.is_category,
        &Some(PhpValue::Bool(false)),
    );
    same("parse_cat_without_taxonomies", &state.flags.is_home, &on());

    // parse_tax_query() on vars given by reference.
    let tax = |vars: Vec<(&str, PhpValue)>| {
        let mut state = QueryState::default();
        let mut vars = p.fill_query_vars(&assoc(vars)).unwrap();
        p.parse_tax_query(&mut state, &HookValue::Null, &mut vars)
            .unwrap();
        (state, vars)
    };
    let (state, vars) = tax(vec![("cat", s("5,-1"))]);
    same("tax_cat_sorted", &field(&vars, "cat"), &Some(&s("-1,5")));
    same("tax_cat_sorted", &state.tax_query, &Some(PhpValue::Null));
    let (_, vars) = tax(vec![("category__and", list(vec![s("7")]))]);
    same(
        "tax_category_and_moved",
        &field(&vars, "category__in"),
        &Some(&list(vec![PhpValue::Int(7)])),
    );
    same(
        "tax_category_and_moved",
        &field(&vars, "category__and"),
        &None,
    );
    let (_, vars) = tax(vec![("tag_slug__in", list(vec![s("b"), s("a"), s("b")]))]);
    same(
        "tax_tag_slugs_sorted",
        &field(&vars, "tag_slug__in"),
        &Some(&list(vec![s("a"), s("b")])),
    );
}
