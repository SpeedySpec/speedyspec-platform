//! The `WP_Query` run-side checks: WordPress 7.2-RC2's statements and answers for a runner built over the ports'
//! neutral answers and a scripted `$wpdb`.

use std::fmt::Debug;

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use super::{a as assoc, ensure, l as list, s};
use crate::{QueryRunner, QueryState};

/// One scripted `$wpdb` answer, for the statement it is paired with.
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    /// `$wpdb->get_col( $sql )`: the column's values, as wpdb gives them (strings, or null for `NULL`).
    Col(Vec<PhpValue>),
    /// `$wpdb->get_results( $sql )`: the rows, each a `stdClass` object of strings, as wpdb gives them.
    Rows(Vec<PhpValue>),
    /// `$wpdb->get_var( $sql )`: the value, as wpdb gives it (a string, or null).
    Var(PhpValue),
}

/// The factory a case builds its runner with: the statements it expects, each with its answer.
type Factory<'a> = dyn Fn(&[(&str, Reply)]) -> Box<dyn QueryRunner> + 'a;

/// `actual == expected`, or the check fails showing both.
fn same<T: PartialEq + Debug + ?Sized>(check: &str, actual: &T, expected: &T) {
    ensure(check, actual == expected, || {
        format!("{actual:?}, expected {expected:?}")
    });
}

/// `$value[ $name ]` of an array with string keys, `None` where it is missing or `value` is not an array.
fn field<'a>(value: &'a PhpValue, name: &str) -> Option<&'a PhpValue> {
    let PhpValue::Array(items) = value else {
        return None;
    };
    items
        .iter()
        .find(|(k, _)| matches!(k, PhpKey::Str(key) if key.as_slice() == name.as_bytes()))
        .map(|(_, v)| v)
}

/// A row `$wpdb->get_results()` gives: a `stdClass` of strings.
fn row(pairs: &[(&str, &str)]) -> PhpValue {
    PhpValue::Object {
        class: "stdClass".into(),
        properties: pairs
            .iter()
            .map(|(k, v)| (PhpKey::Str(k.as_bytes().to_vec()), s(v)))
            .collect(),
    }
}

/// The `stdClass` the `id=>parent` mode leaves in `$this->posts`, both properties cast to int (L3374–3375).
fn id_parent(id: i64, parent: i64) -> PhpValue {
    PhpValue::Object {
        class: "stdClass".into(),
        properties: vec![
            (PhpKey::Str(b"ID".to_vec()), PhpValue::Int(id)),
            (PhpKey::Str(b"post_parent".to_vec()), PhpValue::Int(parent)),
        ],
    }
}

/// `$old_request` (L3217–3223) and the split query's ID request (L3440–3446) for a query with no distinct, join or
/// group by: each line after the first starts `"\n\t\t\t\t\t "`, as RC2's literal holds it.
fn request(found_rows: &str, fields: &str, orderby: &str, limits: &str) -> String {
    format!(
        "SELECT {found_rows}  {fields}\n\t\t\t\t\t FROM wp_posts \n\t\t\t\t\t WHERE 1=1  {WHERE}\n\t\t\t\t\t \n\t\t\t\t\t {orderby}\n\t\t\t\t\t {limits}"
    )
}

/// The `WHERE` of a `post` query with no registered post status: the public statuses clause is empty (L2752–2782).
const WHERE: &str = "AND ((wp_posts.post_type = 'post' AND ()))";

/// The default order (L2530).
const BY_DATE: &str = "ORDER BY wp_posts.post_date DESC";

/// `query( $args )` on a fresh state through a runner scripted with `statements`: the state and the answer.
fn run(
    make: &Factory<'_>,
    check: &str,
    statements: &[(&str, Reply)],
    args: PhpValue,
) -> (QueryState, PhpValue) {
    let runner = make(statements);
    let mut state = QueryState::default();
    let answer = runner.query(&mut state, &HookValue::Null, &args);
    ensure(check, answer.is_ok(), || {
        format!("query() failed: {answer:?}")
    });
    (state, answer.unwrap_or(PhpValue::Null))
}

/// `generate_cache_key( $args, 'SELECT 1' )` on a fresh state: the key and the state.
fn cache_key(make: &Factory<'_>, check: &str, args: PhpValue) -> (Vec<u8>, QueryState) {
    let runner = make(&[]);
    let mut state = QueryState::default();
    let key = runner.generate_cache_key(&mut state, &args, b"SELECT 1");
    ensure(check, key.is_ok(), || {
        format!("generate_cache_key() failed: {key:?}")
    });
    (key.unwrap_or_default(), state)
}

/// `set_found_posts( array( 'no_found_rows' => false, 'posts_per_page' => 2 ), $limits )` with `posts` in
/// `$this->posts`, `found_posts` 9 and `max_num_pages` 5 beforehand, through a runner that runs no statement.
fn found_posts_of(make: &Factory<'_>, check: &str, posts: PhpValue, limits: &str) -> QueryState {
    let runner = make(&[]);
    let mut state = QueryState {
        posts: Some(posts),
        found_posts: Some(PhpValue::Int(9)),
        max_num_pages: Some(PhpValue::Int(5)),
        ..QueryState::default()
    };
    let vars = assoc(vec![
        ("no_found_rows", PhpValue::Bool(false)),
        ("posts_per_page", PhpValue::Int(2)),
    ]);
    let outcome = runner.set_found_posts(&mut state, &HookValue::Null, &vars, &s(limits));
    ensure(check, outcome.is_ok(), || {
        format!("set_found_posts() failed: {outcome:?}")
    });
    state
}

/// Runs every `WP_Query` run-side check against the runners `make` builds, panicking naming the failing check.
///
/// Each case calls `make` with the statements it expects, in order, each paired with its answer. The factory
/// builds a runner over the ports' neutral answers and a `wpdb` double that answers those statements in order: it
/// fails on a statement it was not given (or given out of order, or through another method than the [`Reply`]
/// says), and asserts every statement was run when the runner is dropped.
///
/// The neutral ports: nothing hooked; no options set (`get_option()` answers `false`); no post types and no post
/// statuses registered; no taxonomy (`WP_Tax_Query` not declared, its `get_sql()` empty); `get_post()` and
/// `get_post_type_object()` null; nobody logged in; not the admin, not a REST request, not the main query; no
/// translation; `placeholder_escape()` empty; an object cache that keeps what is set for the runner's life (the
/// non-persistent cache WordPress has without a drop-in); and a wpdb with the `wp_` prefix whose `prepare()` is
/// WordPress's. The `Formatting` port's `wp_parse_args()` parses a query string as `wp_parse_str()` does (every
/// SpeedySpec worker declares it natively).
///
/// The statements and answers are RC2's own, from its `get_posts()` run over the same answers. Each case passes
/// `posts_per_page` itself (the `posts_per_page` option is unset, so it would be `1`).
#[allow(clippy::type_complexity)] // The factory's signature, spelled out for implementors.
pub fn query_runner_suite(make: &dyn Fn(&[(&str, Reply)]) -> Box<dyn QueryRunner>) {
    let ppp = |n: i64| ("posts_per_page", PhpValue::Int(n));
    let ids_request = request("SQL_CALC_FOUND_ROWS", "wp_posts.ID", BY_DATE, "LIMIT 0, 2");
    let found_rows = |n: &str| ("SELECT FOUND_ROWS()", Reply::Var(s(n)));
    let home = [
        (ids_request.as_str(), Reply::Col(vec![s("3"), s("1")])),
        found_rows("7"),
    ];
    let two_nulls = list(vec![PhpValue::Null, PhpValue::Null]);

    // The home query: the split ID request, FOUND_ROWS(), then get_post() of each id (null for the neutral
    // PostObjects, as array_map( 'get_post' ) gives where get_post() finds nothing).
    let (state, posts) = run(make, "home_query_returns_posts", &home, assoc(vec![ppp(2)]));
    same("home_query_returns_posts", &posts, &two_nulls);
    same(
        "home_query_returns_posts",
        &state.posts,
        &Some(two_nulls.clone()),
    );
    same(
        "home_query_returns_posts",
        &state.post_count,
        &Some(PhpValue::Int(2)),
    );

    // fields: 'ids' answers the ints of the ID column.
    let (state, posts) = run(
        make,
        "fields_ids_returns_ids",
        &home,
        assoc(vec![ppp(2), ("fields", s("ids"))]),
    );
    let ids = list(vec![PhpValue::Int(3), PhpValue::Int(1)]);
    same("fields_ids_returns_ids", &posts, &ids);
    same("fields_ids_returns_ids", &state.posts, &Some(ids.clone()));
    same(
        "fields_ids_returns_ids",
        &state.post_count,
        &Some(PhpValue::Int(2)),
    );
    same(
        "fields_ids_returns_ids",
        &state.found_posts,
        &Some(PhpValue::Int(7)),
    );

    // fields: 'id=>parent' answers the id => parent map and keeps the rows with both cast to int.
    let parents_request = request(
        "SQL_CALC_FOUND_ROWS",
        "wp_posts.ID, wp_posts.post_parent",
        BY_DATE,
        "LIMIT 0, 2",
    );
    let (state, map) = run(
        make,
        "fields_id_parent_returns_map",
        &[
            (
                parents_request.as_str(),
                Reply::Rows(vec![
                    row(&[("ID", "3"), ("post_parent", "0")]),
                    row(&[("ID", "1"), ("post_parent", "3")]),
                ]),
            ),
            found_rows("7"),
        ],
        assoc(vec![ppp(2), ("fields", s("id=>parent"))]),
    );
    same(
        "fields_id_parent_returns_map",
        &map,
        &PhpValue::Array(vec![
            (PhpKey::Int(3), PhpValue::Int(0)),
            (PhpKey::Int(1), PhpValue::Int(3)),
        ]),
    );
    same(
        "fields_id_parent_returns_map",
        &state.posts,
        &Some(list(vec![id_parent(3, 0), id_parent(1, 3)])),
    );
    same(
        "fields_id_parent_returns_map",
        &state.post_count,
        &Some(PhpValue::Int(2)),
    );

    // fields: '' is 'all' (L2093), stored back in the query vars.
    let (state, posts) = run(
        make,
        "fields_empty_is_all",
        &home,
        assoc(vec![ppp(2), ("fields", s(""))]),
    );
    same("fields_empty_is_all", &posts, &two_nulls);
    let vars = state.query_vars.clone().unwrap_or(PhpValue::Null);
    same(
        "fields_empty_is_all",
        &field(&vars, "fields"),
        &Some(&s("all")),
    );

    // The split: $this->request is the ID request once split_the_query holds (L3440).
    let (state, _) = run(
        make,
        "home_query_splits_into_id_request",
        &home,
        assoc(vec![ppp(2)]),
    );
    same(
        "home_query_splits_into_id_request",
        &state.request,
        &Some(s(&ids_request)),
    );

    // no_found_rows: no SQL_CALC_FOUND_ROWS and no FOUND_ROWS() (L3203, L3720).
    let lean = request("", "wp_posts.ID", BY_DATE, "LIMIT 0, 2");
    let (state, posts) = run(
        make,
        "no_found_rows_skips_found_rows",
        &[(lean.as_str(), Reply::Col(vec![s("3"), s("1")]))],
        assoc(vec![ppp(2), ("no_found_rows", PhpValue::Bool(true))]),
    );
    same("no_found_rows_skips_found_rows", &posts, &two_nulls);
    same(
        "no_found_rows_skips_found_rows",
        &state.found_posts,
        &Some(PhpValue::Int(0)),
    );
    same(
        "no_found_rows_skips_found_rows",
        &state.max_num_pages,
        &Some(PhpValue::Int(0)),
    );

    // found_posts is max( 0, (int) FOUND_ROWS() ) (L3735).
    let (state, _) = run(
        make,
        "found_posts_from_found_rows",
        &home,
        assoc(vec![ppp(2)]),
    );
    same(
        "found_posts_from_found_rows",
        &state.found_posts,
        &Some(PhpValue::Int(7)),
    );
    let (state, _) = run(
        make,
        "found_posts_from_found_rows",
        &[
            (ids_request.as_str(), Reply::Col(vec![s("3"), s("1")])),
            found_rows("-3"),
        ],
        assoc(vec![ppp(2)]),
    );
    same(
        "found_posts_from_found_rows",
        &state.found_posts,
        &Some(PhpValue::Int(0)),
    );
    same(
        "found_posts_from_found_rows",
        &state.max_num_pages,
        &Some(PhpValue::Int(0)),
    );

    // max_num_pages is ceil( found_posts / posts_per_page ) (L3763).
    let (state, _) = run(
        make,
        "max_num_pages_is_ceil",
        &[
            (ids_request.as_str(), Reply::Col(vec![s("3"), s("1")])),
            found_rows("5"),
        ],
        assoc(vec![ppp(2)]),
    );
    same(
        "max_num_pages_is_ceil",
        &state.found_posts,
        &Some(PhpValue::Int(5)),
    );
    same(
        "max_num_pages_is_ceil",
        &state.max_num_pages,
        &Some(PhpValue::Int(3)),
    );
    let (state, _) = run(make, "max_num_pages_is_ceil", &home, assoc(vec![ppp(2)]));
    same(
        "max_num_pages_is_ceil",
        &state.max_num_pages,
        &Some(PhpValue::Int(4)),
    );

    // posts_per_page -1: nopaging, no limits, so no split and no FOUND_ROWS(); found_posts counts the rows.
    let all = request("", "wp_posts.*", BY_DATE, "");
    let (state, posts) = run(
        make,
        "posts_per_page_minus_one_has_no_limits",
        &[(
            all.as_str(),
            Reply::Rows(vec![
                row(&[("ID", "3"), ("post_parent", "0")]),
                row(&[("ID", "1"), ("post_parent", "0")]),
            ]),
        )],
        assoc(vec![ppp(-1)]),
    );
    same("posts_per_page_minus_one_has_no_limits", &posts, &two_nulls);
    same(
        "posts_per_page_minus_one_has_no_limits",
        &state.request,
        &Some(s(&all)),
    );
    same(
        "posts_per_page_minus_one_has_no_limits",
        &state.found_posts,
        &Some(PhpValue::Int(2)),
    );
    same(
        "posts_per_page_minus_one_has_no_limits",
        &state.max_num_pages,
        &Some(PhpValue::Int(0)),
    );

    // set_found_posts() without limits: null posts are 0, anything not an array is 1 (L3738–3743); max_num_pages
    // is left as it was.
    let state = found_posts_of(make, "set_found_posts_null_is_zero", PhpValue::Null, "");
    same(
        "set_found_posts_null_is_zero",
        &state.found_posts,
        &Some(PhpValue::Int(0)),
    );
    same(
        "set_found_posts_null_is_zero",
        &state.max_num_pages,
        &Some(PhpValue::Int(5)),
    );
    let state = found_posts_of(
        make,
        "set_found_posts_non_array_is_one",
        row(&[("ID", "3")]),
        "",
    );
    same(
        "set_found_posts_non_array_is_one",
        &state.found_posts,
        &Some(PhpValue::Int(1)),
    );
    // An empty array returns before FOUND_ROWS(), even with limits (L3720).
    let state = found_posts_of(
        make,
        "set_found_posts_empty_array_returns_early",
        list(vec![]),
        "LIMIT 0, 2",
    );
    same(
        "set_found_posts_empty_array_returns_early",
        &state.found_posts,
        &Some(PhpValue::Int(9)),
    );
    same(
        "set_found_posts_empty_array_returns_early",
        &state.max_num_pages,
        &Some(PhpValue::Int(5)),
    );

    // generate_cache_key(): post types, statuses and post__in are sorted (and post__in deduplicated) first.
    let a = assoc(vec![
        ("post_type", list(vec![s("page"), s("post")])),
        ("post_status", list(vec![s("publish"), s("draft")])),
        (
            "post__in",
            list(vec![PhpValue::Int(3), PhpValue::Int(1), PhpValue::Int(2)]),
        ),
    ]);
    let b = assoc(vec![
        (
            "post__in",
            list(vec![PhpValue::Int(2), PhpValue::Int(3), PhpValue::Int(1)]),
        ),
        ("post_status", list(vec![s("draft"), s("publish")])),
        ("post_type", list(vec![s("post"), s("page")])),
    ]);
    let expected = b"wp_query:7c4750e7de8eca6dbb177b4c1c830664".to_vec();
    let (key_a, _) = cache_key(make, "cache_key_is_deterministic", a.clone());
    let (key_b, _) = cache_key(make, "cache_key_is_deterministic", b);
    same("cache_key_is_deterministic", &key_a, &expected);
    same("cache_key_is_deterministic", &key_b, &expected);

    // The key is "wp_query:" and md5( serialize( $args ) . $sql ), and is stored in $this->query_cache_key; an
    // empty post_type is 'post' and a missing orderby 'date'.
    let (key, state) = cache_key(
        make,
        "cache_key_has_wp_query_prefix_and_is_stored",
        list(vec![]),
    );
    let defaulted = b"wp_query:df0b1dba0b98e79a5d8f379ca69e6df5".to_vec();
    same(
        "cache_key_has_wp_query_prefix_and_is_stored",
        &key,
        &defaulted,
    );
    same(
        "cache_key_has_wp_query_prefix_and_is_stored",
        &state.query_cache_key,
        &Some(PhpValue::Str(defaulted.clone())),
    );
    let (key, _) = cache_key(
        make,
        "cache_key_has_wp_query_prefix_and_is_stored",
        assoc(vec![("post_type", s("post")), ("orderby", s("date"))]),
    );
    same(
        "cache_key_has_wp_query_prefix_and_is_stored",
        &key,
        &defaulted,
    );

    // The arguments that do not change the result are unset first (L5058–5066).
    let PhpValue::Array(mut c) = a else {
        unreachable!()
    };
    for (name, value) in [
        ("cache_results", PhpValue::Bool(true)),
        ("fields", s("ids")),
        ("lazy_load_term_meta", PhpValue::Bool(false)),
        ("update_post_meta_cache", PhpValue::Bool(false)),
        ("update_post_term_cache", PhpValue::Bool(true)),
        ("update_menu_item_cache", PhpValue::Bool(true)),
        ("suppress_filters", PhpValue::Bool(true)),
    ] {
        c.push((PhpKey::Str(name.as_bytes().to_vec()), value));
    }
    let (key_c, _) = cache_key(make, "cache_key_ignores_unset_args", PhpValue::Array(c));
    same("cache_key_ignores_unset_args", &key_c, &expected);

    // ORDER BY RAND() is not cacheable (L3269): both runs query, and no key is generated.
    let rand_request = request(
        "SQL_CALC_FOUND_ROWS",
        "wp_posts.ID",
        "ORDER BY RAND()",
        "LIMIT 0, 2",
    );
    twice(
        make,
        "rand_orderby_is_uncacheable",
        &rand_request,
        assoc(vec![ppp(2), ("orderby", s("rand"))]),
    );

    // cache_results false: both runs query, and no key is generated.
    twice(
        make,
        "cache_results_false_runs_sql_each_time",
        &ids_request,
        assoc(vec![ppp(2), ("cache_results", PhpValue::Bool(false))]),
    );
    // cache_results on (the default): the first run queries and stores the ids, found_posts and max_num_pages
    // under its key (L3349–3356); the second is answered from the query cache (L3292–3306), so the factory's
    // double, given the statements once, sees them once.
    let runner = make(&home);
    let mut state = QueryState::default();
    let args = assoc(vec![ppp(2), ("fields", s("ids"))]);
    for _ in 0..2 {
        let posts = runner.query(&mut state, &HookValue::Null, &args);
        ensure(
            "cache_results_answers_second_run_from_cache",
            posts.is_ok(),
            || format!("query() failed: {posts:?}"),
        );
        same(
            "cache_results_answers_second_run_from_cache",
            &posts.unwrap_or(PhpValue::Null),
            &ids,
        );
        same(
            "cache_results_answers_second_run_from_cache",
            &state.found_posts,
            &Some(PhpValue::Int(7)),
        );
        same(
            "cache_results_answers_second_run_from_cache",
            &state.max_num_pages,
            &Some(PhpValue::Int(4)),
        );
    }
    let key = match &state.query_cache_key {
        Some(PhpValue::Str(key)) => key.clone(),
        _ => Vec::new(),
    };
    ensure(
        "cache_results_answers_second_run_from_cache",
        key.starts_with(b"wp_query:") && key.len() == 41,
        || {
            format!(
                "a wp_query: md5 key, not {:?}",
                String::from_utf8_lossy(&key)
            )
        },
    );
    drop(runner);

    // The deprecated lazy-load methods answer $check (L5172, L5187).
    let runner = make(&[]);
    for check in [s("x"), PhpValue::Null, PhpValue::Int(0)] {
        let term = runner.lazyload_term_meta(check.clone(), &PhpValue::Int(5));
        same(
            "lazyload_term_meta_returns_check",
            &term.ok(),
            &Some(check.clone()),
        );
        let comment = runner.lazyload_comment_meta(check.clone(), &PhpValue::Int(5));
        same(
            "lazyload_comment_meta_returns_check",
            &comment.ok(),
            &Some(check),
        );
    }
    drop(runner);

    // A home query that is not a comment feed runs only the posts statements: $this->comments stays unset (init()
    // removes it) and comment_count 0.
    let (state, _) = run(
        make,
        "neutral_home_query_runs_no_comment_sql",
        &home,
        assoc(vec![ppp(2)]),
    );
    same(
        "neutral_home_query_runs_no_comment_sql",
        &state.comments,
        &None,
    );
    same(
        "neutral_home_query_runs_no_comment_sql",
        &state.comment_count,
        &Some(PhpValue::Int(0)),
    );

    // query( 'posts_per_page=2' ): wp_parse_args() parses the string into $this->query.
    let (state, posts) = run(make, "string_query_is_parsed", &home, s("posts_per_page=2"));
    same("string_query_is_parsed", &posts, &two_nulls);
    same(
        "string_query_is_parsed",
        &state.query,
        &Some(assoc(vec![("posts_per_page", s("2"))])),
    );
    let vars = state.query_vars.clone().unwrap_or(PhpValue::Null);
    same(
        "string_query_is_parsed",
        &field(&vars, "posts_per_page"),
        &Some(&PhpValue::Int(2)),
    );
}

/// `query( $args )` twice on one state, each run answered by `sql` (two ids) and `SELECT FOUND_ROWS()`: both runs
/// query, and `$this->query_cache_key` stays `''`.
fn twice(make: &Factory<'_>, check: &str, sql: &str, args: PhpValue) {
    let answers = || Reply::Col(vec![s("3"), s("1")]);
    let runner = make(&[
        (sql, answers()),
        ("SELECT FOUND_ROWS()", Reply::Var(s("7"))),
        (sql, answers()),
        ("SELECT FOUND_ROWS()", Reply::Var(s("7"))),
    ]);
    let mut state = QueryState::default();
    for _ in 0..2 {
        let posts = runner.query(&mut state, &HookValue::Null, &args);
        ensure(check, posts.is_ok(), || {
            format!("query() failed: {posts:?}")
        });
        same(check, &state.found_posts, &Some(PhpValue::Int(7)));
    }
    same(check, &state.query_cache_key, &Some(s("")));
}
