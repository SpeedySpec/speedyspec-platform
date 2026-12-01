//! The checks every query implementation passes, so every implementation's answers agree.
//!
//! The `WP_Meta_Query` cases are WordPress 7.2-RC2's own answers, recorded with their exact SQL (the server's
//! compat/meta-query recording). The `WP_Date_Query` cases are its answers from the compat/date-query recording,
//! for a site as WordPress installs it: single site, nothing hooked, `wp_` tables, `start_of_week` and the time
//! zone unset (UTC). The `WP_Query` parse-side cases are its answers from the compat/query recordings, for a parser
//! over the ports' neutral answers. The `WP_Query` run-side cases are its statements and answers for a runner over
//! the same neutral answers and a scripted `$wpdb`. The loop, postdata and conditionals cases are its answers,
//! globals and actions for a loop over the same neutral answers and in-memory globals.

use speedyspec_php_serialize::semantics::is_integer_key;
use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{DateQueries, DateQueryState, MetaQueries, MetaQueryState, QueryError};

mod loop_;
mod parser;
mod runner;

pub use loop_::{LoopUnderTest, LoopWorld, query_loop_suite};
pub use parser::query_parser_suite;
pub use runner::{Reply, query_runner_suite};

fn ensure(check: &str, ok: bool, detail: impl FnOnce() -> String) {
    assert!(ok, "query check `{check}` failed: {}", detail());
}

/// A string value.
fn s(text: &str) -> PhpValue {
    PhpValue::Str(text.as_bytes().to_vec())
}

/// An array from `(key, value)` pairs, the keys stored as PHP stores them (`"0"` is the int `0`).
fn a(pairs: Vec<(&str, PhpValue)>) -> PhpValue {
    PhpValue::Array(
        pairs
            .into_iter()
            .map(|(k, v)| {
                let key = if is_integer_key(k.as_bytes()) {
                    PhpKey::Int(k.parse().expect("an integer key"))
                } else {
                    PhpKey::Str(k.as_bytes().to_vec())
                };
                (key, v)
            })
            .collect(),
    )
}

/// A PHP list.
fn l(values: Vec<PhpValue>) -> PhpValue {
    PhpValue::Array(
        values
            .into_iter()
            .enumerate()
            .map(|(i, v)| (PhpKey::Int(i as i64), v))
            .collect(),
    )
}

/// A first-order clause after `get_sql()`: its own fields, then `compare`, `compare_key`, `alias` and `cast` in
/// the order WordPress sets those it lacks.
fn compiled(
    fields: Vec<(&str, PhpValue)>,
    compare: &str,
    compare_key: &str,
    alias: &str,
    cast: &str,
) -> PhpValue {
    let mut out = fields;
    for (name, value) in [
        ("compare", compare),
        ("compare_key", compare_key),
        ("alias", alias),
        ("cast", cast),
    ] {
        match out.iter_mut().find(|(k, _)| *k == name) {
            Some(slot) => slot.1 = s(value),
            None => out.push((name, s(value))),
        }
    }
    a(out)
}

/// `get_sql()` of a constructed query: the recorded join, where, table aliases and clauses.
struct SqlCase {
    check: &'static str,
    query: PhpValue,
    ty: &'static str,
    table: &'static str,
    column: &'static str,
    join: &'static str,
    where_: &'static str,
    aliases: &'static [&'static str],
    clauses: PhpValue,
}

/// `get_sql()`'s `array( 'join' => …, 'where' => … )` as its two strings; `None` for anything else.
fn join_where(sql: &PhpValue) -> Option<(String, String)> {
    let PhpValue::Array(items) = sql else {
        return None;
    };
    let text = |name: &str| match items
        .iter()
        .find(|(k, _)| *k == PhpKey::Str(name.as_bytes().to_vec()))
    {
        Some((_, PhpValue::Str(s))) => Some(String::from_utf8_lossy(s).into_owned()),
        _ => None,
    };
    (items.len() == 2)
        .then_some(())
        .and(text("join").zip(text("where")))
}

fn sql_case(q: &dyn MetaQueries, case: SqlCase) {
    let mut state = built(q, &case.query);
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        case.ty.as_bytes(),
        case.table.as_bytes(),
        case.column.as_bytes(),
        &HookValue::Null,
    );
    let (join, where_) = match sql.as_ref().ok().and_then(join_where) {
        Some(parts) => parts,
        None => panic!(
            "query check `{}` failed: get_sql() gave {sql:?}",
            case.check
        ),
    };
    ensure(case.check, join == case.join, || {
        format!("join {join:?}, expected {:?}", case.join)
    });
    ensure(case.check, where_ == case.where_, || {
        format!("where {where_:?}, expected {:?}", case.where_)
    });
    ensure(
        case.check,
        state.table_aliases == l(case.aliases.iter().map(|a| s(a)).collect()),
        || {
            format!(
                "table aliases {:?}, expected {:?}",
                state.table_aliases, case.aliases
            )
        },
    );
    ensure(case.check, state.clauses == case.clauses, || {
        format!("clauses {:?}, expected {:?}", state.clauses, case.clauses)
    });
}

fn post(
    check: &'static str,
    query: PhpValue,
    join: &'static str,
    where_: &'static str,
    aliases: &'static [&'static str],
    clauses: PhpValue,
) -> SqlCase {
    SqlCase {
        check,
        query,
        ty: "post",
        table: "wp_posts",
        column: "ID",
        join,
        where_,
        aliases,
        clauses,
    }
}

const POSTMETA_JOIN: &str = " INNER JOIN wp_postmeta ON ( wp_posts.ID = wp_postmeta.post_id )";

/// Runs every `WP_Meta_Query` check against `q`, panicking naming the failing check.
///
/// `q` runs over a wpdb as WordPress's is set up on a single site with the prefix `wp_`: its meta tables
/// ([`MetaTables`](crate::MetaTables)) hold `wp_postmeta` and `wp_commentmeta` and nothing for a `nonexistent`
/// type, and `prepare()` quotes and escapes as `wpdb::prepare()` does. No filter is hooked. The cases use no `%`, so no placeholder escape shows.
pub fn meta_queries_suite(q: &dyn MetaQueries) {
    construct_cases(q);
    cast_cases(q);
    sql_cases(q);
    type_error_cases(q);
    clause_cases(q);
    bytes_cases(q);

    // A type without a meta table: get_sql() is WordPress's false, and the state keeps its tables unset.
    let mut state = built(q, &l(vec![a(vec![("key", s("a")), ("value", s("1"))])]));
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        b"nonexistent",
        b"wp_x",
        b"ID",
        &HookValue::Null,
    );
    ensure(
        "get_sql_without_meta_table",
        matches!(sql, Ok(PhpValue::Bool(false))),
        || format!("{sql:?}"),
    );
    ensure(
        "get_sql_without_meta_table",
        state.meta_table == PhpValue::Null,
        || format!("{state:?}"),
    );

    // An empty query: no join and no where, but the tables are set.
    let mut state = built(q, &a(vec![("relation", s("OR"))]));
    ensure("construct_relation_only", state.relation == s("OR"), || {
        format!("{state:?}")
    });
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        b"post",
        b"wp_posts",
        b"ID",
        &HookValue::Null,
    );
    ensure(
        "get_sql_empty",
        sql.as_ref().ok().and_then(join_where) == Some((String::new(), String::new())),
        || format!("{sql:?}"),
    );
    ensure(
        "get_sql_empty",
        state.meta_id_column == s("post_id"),
        || format!("{state:?}"),
    );

    // parse_query_vars(): the primary clause from meta_key and meta_value.
    let mut state = MetaQueryState::default();
    q.parse_query_vars(
        &mut state,
        &a(vec![("meta_key", s("color")), ("meta_value", s("red"))]),
    )
    .unwrap_or_else(|e| panic!("query check `parse_query_vars_primary` failed: {e}"));
    let expected = a(vec![
        ("0", a(vec![("key", s("color")), ("value", s("red"))])),
        ("relation", s("OR")),
    ]);
    ensure(
        "parse_query_vars_primary",
        state.queries == expected,
        || format!("{:?}", state.queries),
    );
    ensure(
        "parse_query_vars_primary",
        state.relation == s("AND"),
        || format!("{state:?}"),
    );

    // parse_query_vars(): the primary clause first and on its own, then meta_query.
    let mut state = MetaQueryState::default();
    let vars = a(vec![
        ("meta_key", s("k")),
        ("meta_value", s("v")),
        (
            "meta_query",
            l(vec![a(vec![("key", s("a")), ("value", s("1"))])]),
        ),
    ]);
    q.parse_query_vars(&mut state, &vars)
        .unwrap_or_else(|e| panic!("query check `parse_query_vars_with_meta_query` failed: {e}"));
    // sanitize_query() writes each level's relation last.
    let expected = a(vec![
        ("0", a(vec![("key", s("k")), ("value", s("v"))])),
        (
            "1",
            a(vec![
                ("0", a(vec![("key", s("a")), ("value", s("1"))])),
                ("relation", s("OR")),
            ]),
        ),
        ("relation", s("AND")),
    ]);
    ensure(
        "parse_query_vars_with_meta_query",
        state.queries == expected,
        || format!("{:?}", state.queries),
    );
}

/// SQL text is bytes: a latin1 meta key and value (`caf\xE9`, `\xE9t\xE9`), which are not UTF-8, reach the SQL
/// byte for byte, through `get_sql()` and through `get_sql_for_clause()`.
fn bytes_cases(q: &dyn MetaQueries) {
    let b = |bytes: &[u8]| PhpValue::Str(bytes.to_vec());
    let query = l(vec![a(vec![
        ("key", b(b"caf\xE9")),
        ("value", b(b"\xE9t\xE9")),
    ])]);
    let mut state = built(q, &query);
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        b"post",
        b"wp_posts",
        b"ID",
        &HookValue::Null,
    );
    let expected = a(vec![
        ("join", s(POSTMETA_JOIN)),
        (
            "where",
            b(b" AND ( \n  ( wp_postmeta.meta_key = 'caf\xE9' AND wp_postmeta.meta_value = '\xE9t\xE9' )\n)"),
        ),
    ]);
    ensure(
        "get_sql_latin1_bytes",
        matches!(&sql, Ok(v) if *v == expected),
        || format!("{sql:?}"),
    );

    let mut clause = a(vec![("key", b(b"caf\xE9")), ("compare", s("NOT EXISTS"))]);
    let sql = q
        .get_sql_for_clause(&mut state, &HookValue::Null, &mut clause, &a(vec![]), b"")
        .unwrap_or_else(|e| panic!("query check `get_sql_for_clause_latin1_bytes` failed: {e}"));
    let join: &[u8] = b" LEFT JOIN wp_postmeta AS mt1 ON ( wp_posts.ID = mt1.post_id AND mt1.meta_key = 'caf\xE9' )";
    ensure(
        "get_sql_for_clause_latin1_bytes",
        sql.join == [join] && sql.where_ == [b"mt1.post_id IS NULL".as_slice()],
        || format!("{sql:?}"),
    );
}

/// `q.construct( $query )`, which these cases expect to succeed.
fn built(q: &dyn MetaQueries, query: &PhpValue) -> MetaQueryState {
    q.construct(query)
        .unwrap_or_else(|e| panic!("query check `construct` failed: {e}"))
}

/// The `TypeError`s WordPress raises, with PHP's messages.
fn type_error_cases(q: &dyn MetaQueries) {
    let type_error = |check: &str, got: Result<String, QueryError>, message: &str| {
        let ok = matches!(&got, Err(QueryError::Type(m)) if m == message);
        ensure(check, ok, || {
            format!("{got:?}, expected TypeError {message:?}")
        });
    };
    let strtoupper = "strtoupper(): Argument #1 ($string) must be of type string, array given";

    let array_type = l(vec![s("DATE")]);
    type_error(
        "get_cast_for_type_array",
        q.get_cast_for_type(&array_type),
        strtoupper,
    );
    let mut state = built(q, &l(vec![a(vec![("key", s("a")), ("type", array_type)])]));
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        b"post",
        b"wp_posts",
        b"ID",
        &HookValue::Null,
    );
    type_error("get_sql_array_type", sql.map(|_| String::new()), strtoupper);

    let mut state = built(
        q,
        &l(vec![a(vec![
            ("key", l(vec![s("a"), s("b")])),
            ("compare_key", s("=")),
        ])]),
    );
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        b"post",
        b"wp_posts",
        b"ID",
        &HookValue::Null,
    );
    type_error(
        "get_sql_trim_array_key",
        sql.map(|_| String::new()),
        "trim(): Argument #1 ($string) must be of type string, array given",
    );

    let mut state = built(
        q,
        &l(vec![a(vec![("key", s("k")), ("compare_key", s("IN"))])]),
    );
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        b"post",
        b"wp_posts",
        b"ID",
        &HookValue::Null,
    );
    type_error(
        "get_sql_count_string_key",
        sql.map(|_| String::new()),
        "count(): Argument #1 ($value) must be of type Countable|array, string given",
    );
}

/// `get_sql_for_clause()` and `find_compatible_table_alias()` called directly, after `get_sql()` set the tables.
fn clause_cases(q: &dyn MetaQueries) {
    let mut state = built(q, &l(vec![a(vec![("key", s("a")), ("value", s("1"))])]));
    let _ = q.get_sql(
        &mut state,
        &HookValue::Null,
        b"post",
        b"wp_posts",
        b"ID",
        &HookValue::Null,
    );

    // A sibling under OR with a positive compare shares its alias.
    let sibling = compiled(
        vec![("key", s("a")), ("value", s("1"))],
        "=",
        "=",
        "wp_postmeta",
        "CHAR",
    );
    let parent = a(vec![("0", sibling), ("relation", s("OR"))]);
    let clause = a(vec![("key", s("b")), ("compare", s("="))]);
    let alias = q.find_compatible_table_alias(&state, &HookValue::Null, &clause, &parent);
    ensure(
        "find_compatible_table_alias_or",
        matches!(&alias, Ok(Some(a)) if a == b"wp_postmeta"),
        || format!("{alias:?}"),
    );
    // Under AND with different keys it does not.
    let parent = match parent {
        PhpValue::Array(mut items) => {
            items[1].1 = s("AND");
            PhpValue::Array(items)
        }
        other => other,
    };
    let alias = q.find_compatible_table_alias(&state, &HookValue::Null, &clause, &parent);
    ensure(
        "find_compatible_table_alias_and",
        matches!(alias, Ok(None)),
        || format!("{alias:?}"),
    );

    // A clause compiled alone: a new aliased join, its fields set, kept under its (int-like) key.
    let mut clause = a(vec![("key", s("b")), ("value", l(vec![s("1"), s("2")]))]);
    let sql = q.get_sql_for_clause(
        &mut state,
        &HookValue::Null,
        &mut clause,
        &a(vec![("relation", s("AND"))]),
        b"7",
    );
    let sql = sql.unwrap_or_else(|e| panic!("query check `get_sql_for_clause` failed: {e}"));
    ensure(
        "get_sql_for_clause",
        sql.join == [" INNER JOIN wp_postmeta AS mt1 ON ( wp_posts.ID = mt1.post_id )".as_bytes()],
        || format!("{:?}", sql.join),
    );
    ensure(
        "get_sql_for_clause",
        sql.where_ == ["( mt1.meta_key = 'b' AND mt1.meta_value IN ('1','2') )".as_bytes()],
        || format!("{:?}", sql.where_),
    );
    let expected = compiled(
        vec![("key", s("b")), ("value", l(vec![s("1"), s("2")]))],
        "IN",
        "=",
        "mt1",
        "CHAR",
    );
    ensure("get_sql_for_clause", clause == expected, || {
        format!("{clause:?}")
    });
    let kept = match &state.clauses {
        PhpValue::Array(items) => items
            .iter()
            .find(|(k, _)| *k == PhpKey::Int(7))
            .map(|(_, v)| v.clone()),
        _ => None,
    };
    ensure("get_sql_for_clause", kept == Some(expected), || {
        format!("{:?}", state.clauses)
    });
}

/// `sanitize_relation()` (L272) and where WordPress 7.2 applies it: the constructor, each level, a first-order
/// clause's own `relation`, and a clause an empty `value` leaves without `key` or `value`.
fn relation_cases(q: &dyn MetaQueries) {
    for (relation, expected) in [
        (s("OR"), "OR"),
        (s("or"), "OR"),
        (s("Or"), "OR"),
        (s("AND"), "AND"),
        (s("xor"), "AND"),
        (s(""), "AND"),
        (l(vec![s("OR")]), "AND"),
        (PhpValue::Int(1), "AND"),
        (PhpValue::Null, "AND"),
    ] {
        let actual = q.sanitize_relation(&relation);
        ensure("sanitize_relation", actual == expected, || {
            format!("{relation:?} gave {actual}, expected {expected}")
        });
    }

    // An array relation is AND, not strtoupper()'s TypeError.
    let state = built(
        q,
        &a(vec![
            ("relation", l(vec![s("OR")])),
            ("0", a(vec![("key", s("a")), ("value", s("1"))])),
            ("1", a(vec![("key", s("b")), ("value", s("2"))])),
        ]),
    );
    ensure(
        "construct_array_relation",
        state.relation == s("AND") && state.has_or_relation == PhpValue::Bool(false),
        || format!("{state:?}"),
    );
    ensure(
        "construct_array_relation",
        matches!(&state.queries, PhpValue::Array(items)
            if items.last() == Some(&(PhpKey::Str(b"relation".to_vec()), s("AND")))),
        || format!("{:?}", state.queries),
    );

    // A first-order clause's own relation is kept, sanitized.
    let state = built(q, &l(vec![a(vec![("key", s("a")), ("relation", s("or"))])]));
    let expected = a(vec![
        ("0", a(vec![("key", s("a")), ("relation", s("OR"))])),
        ("relation", s("OR")),
    ]);
    ensure(
        "construct_clause_relation",
        state.queries == expected,
        || format!("{:?}", state.queries),
    );

    // An empty value leaves a clause that is no longer first-order: it is sanitized as a nested query, which
    // keeps the nested clause and drops the rest.
    let state = built(
        q,
        &l(vec![a(vec![
            ("value", l(Vec::new())),
            ("compare", s("IN")),
            ("0", a(vec![("key", s("b"))])),
        ])]),
    );
    let expected = a(vec![
        (
            "0",
            a(vec![("0", a(vec![("key", s("b"))])), ("relation", s("OR"))]),
        ),
        ("relation", s("OR")),
    ]);
    ensure(
        "construct_emptied_clause",
        state.queries == expected,
        || format!("{:?}", state.queries),
    );
}

/// The constructor and `sanitize_query()`.
fn construct_cases(q: &dyn MetaQueries) {
    relation_cases(q);

    let state = built(q, &l(Vec::new()));
    ensure(
        "construct_empty",
        state == MetaQueryState::default(),
        || format!("{state:?}"),
    );

    let state = built(
        q,
        &l(vec![a(vec![
            ("key", s("color")),
            ("compare", s("=")),
            ("value", s("red")),
        ])]),
    );
    let expected = a(vec![
        (
            "0",
            a(vec![
                ("key", s("color")),
                ("compare", s("=")),
                ("value", s("red")),
            ]),
        ),
        ("relation", s("OR")),
    ]);
    ensure(
        "construct_single_clause_is_or",
        state.queries == expected,
        || format!("{:?}", state.queries),
    );
    ensure(
        "construct_single_clause_is_or",
        state.relation == s("AND"),
        || format!("{state:?}"),
    );
    ensure(
        "construct_single_clause_is_or",
        state.has_or_relation == PhpValue::Bool(false),
        || format!("{state:?}"),
    );

    let state = built(
        q,
        &a(vec![
            ("relation", s("or")),
            ("0", a(vec![("key", s("a")), ("value", s("1"))])),
            ("1", a(vec![("key", s("b")), ("value", s("2"))])),
        ]),
    );
    ensure("construct_lowercase_or", state.relation == s("OR"), || {
        format!("{state:?}")
    });
    ensure(
        "construct_lowercase_or",
        state.has_or_relation == PhpValue::Bool(true),
        || format!("{state:?}"),
    );

    // Empty groups go; a group left with one clause is called OR.
    let state = built(
        q,
        &a(vec![
            ("relation", s("AND")),
            ("0", a(vec![("key", s("a")), ("value", s("1"))])),
            (
                "1",
                a(vec![
                    ("relation", s("OR")),
                    ("0", l(Vec::new())),
                    ("1", l(Vec::new())),
                ]),
            ),
        ]),
    );
    let expected = a(vec![
        ("0", a(vec![("key", s("a")), ("value", s("1"))])),
        ("relation", s("OR")),
    ]);
    ensure(
        "sanitize_drops_empty_groups",
        state.queries == expected,
        || format!("{:?}", state.queries),
    );

    // An empty value array is unset; items that are not arrays are dropped.
    let mut state = MetaQueryState::default();
    let clean = q
        .sanitize_query(
            &mut state,
            &l(vec![
                a(vec![("key", s("k")), ("value", l(Vec::new()))]),
                s("not an array"),
                PhpValue::Int(5),
            ]),
        )
        .unwrap_or_else(|e| panic!("query check `sanitize_unsets_empty_value` failed: {e}"));
    let expected = a(vec![("0", a(vec![("key", s("k"))])), ("relation", s("OR"))]);
    ensure("sanitize_unsets_empty_value", clean == expected, || {
        format!("{clean:?}")
    });
}

/// `get_cast_for_type()`.
fn cast_cases(q: &dyn MetaQueries) {
    for (ty, cast) in [
        (s("NUMERIC"), "SIGNED"),
        (s("numeric"), "SIGNED"),
        (s("decimal(10,2)"), "DECIMAL(10,2)"),
        (s("NUMERIC(10, 2)"), "NUMERIC(10, 2)"),
        (s("DECIMAL(10,)"), "CHAR"),
        (s("NUMERIC()"), "CHAR"),
        (s(" DATE"), "CHAR"),
        (s("FLOAT"), "CHAR"),
        (s("DATE; DROP TABLE x"), "CHAR"),
        (s("Date"), "DATE"),
        (PhpValue::Null, "CHAR"),
        (PhpValue::Int(0), "CHAR"),
    ] {
        let got = q
            .get_cast_for_type(&ty)
            .unwrap_or_else(|e| panic!("query check `get_cast_for_type` failed: {ty:?}: {e}"));
        ensure("get_cast_for_type", got == cast, || {
            format!("{ty:?} gave {got:?}, expected {cast:?}")
        });
    }
}

/// `get_sql()`'s SQL, aliases and clauses, as WordPress 7.2-RC2 recorded them.
fn sql_cases(q: &dyn MetaQueries) {
    let color = |compare: &str, value: PhpValue| {
        l(vec![a(vec![
            ("key", s("color")),
            ("compare", s(compare)),
            ("value", value),
        ])])
    };
    let color_clause = |compare: &str, value: PhpValue| {
        a(vec![(
            "wp_postmeta",
            compiled(
                vec![
                    ("key", s("color")),
                    ("compare", s(compare)),
                    ("value", value),
                ],
                compare,
                "=",
                "wp_postmeta",
                "CHAR",
            ),
        )])
    };
    let red_blue = || l(vec![s("red"), s("blue")]);
    let one_five = || l(vec![PhpValue::Int(1), PhpValue::Int(5)]);
    let ab = |k: &str, v: &str| a(vec![("key", s(k)), ("value", s(v))]);
    let ab_compiled = |k: &str, v: &str, alias: &str| {
        compiled(
            vec![("key", s(k)), ("value", s(v))],
            "=",
            "=",
            alias,
            "CHAR",
        )
    };

    for case in [
        post(
            "sql_equals",
            color("=", s("red")),
            POSTMETA_JOIN,
            " AND ( \n  ( wp_postmeta.meta_key = 'color' AND wp_postmeta.meta_value = 'red' )\n)",
            &["wp_postmeta"],
            color_clause("=", s("red")),
        ),
        post(
            "sql_not_equals",
            color("!=", s("red")),
            POSTMETA_JOIN,
            " AND ( \n  ( wp_postmeta.meta_key = 'color' AND wp_postmeta.meta_value != 'red' )\n)",
            &["wp_postmeta"],
            color_clause("!=", s("red")),
        ),
        post(
            "sql_in",
            color("IN", red_blue()),
            POSTMETA_JOIN,
            " AND ( \n  ( wp_postmeta.meta_key = 'color' AND wp_postmeta.meta_value IN ('red','blue') )\n)",
            &["wp_postmeta"],
            color_clause("IN", red_blue()),
        ),
        post(
            "sql_between",
            color("BETWEEN", one_five()),
            POSTMETA_JOIN,
            " AND ( \n  ( wp_postmeta.meta_key = 'color' AND wp_postmeta.meta_value BETWEEN '1' AND '5' )\n)",
            &["wp_postmeta"],
            color_clause("BETWEEN", one_five()),
        ),
        post(
            "sql_not_exists",
            l(vec![a(vec![
                ("key", s("color")),
                ("compare", s("NOT EXISTS")),
            ])]),
            " LEFT JOIN wp_postmeta ON ( wp_posts.ID = wp_postmeta.post_id AND wp_postmeta.meta_key = 'color' )",
            " AND ( \n  wp_postmeta.post_id IS NULL\n)",
            &["wp_postmeta"],
            a(vec![(
                "wp_postmeta",
                compiled(
                    vec![("key", s("color")), ("compare", s("NOT EXISTS"))],
                    "NOT EXISTS",
                    "=",
                    "wp_postmeta",
                    "CHAR",
                ),
            )]),
        ),
        post(
            "sql_cast_decimal_between",
            l(vec![a(vec![
                ("key", s("n")),
                ("value", l(vec![PhpValue::Int(1), PhpValue::Int(10)])),
                ("compare", s("BETWEEN")),
                ("type", s("DECIMAL(10,2)")),
            ])]),
            POSTMETA_JOIN,
            " AND ( \n  ( wp_postmeta.meta_key = 'n' AND CAST(wp_postmeta.meta_value AS DECIMAL(10,2)) BETWEEN '1' AND '10' )\n)",
            &["wp_postmeta"],
            a(vec![(
                "wp_postmeta",
                compiled(
                    vec![
                        ("key", s("n")),
                        ("value", l(vec![PhpValue::Int(1), PhpValue::Int(10)])),
                        ("compare", s("BETWEEN")),
                        ("type", s("DECIMAL(10,2)")),
                    ],
                    "BETWEEN",
                    "=",
                    "wp_postmeta",
                    "DECIMAL(10,2)",
                ),
            )]),
        ),
        post(
            "sql_compare_key_not_equals",
            l(vec![a(vec![("key", s("ab")), ("compare_key", s("!="))])]),
            POSTMETA_JOIN,
            " AND ( \n  NOT EXISTS (SELECT 1 FROM wp_postmeta mt1 WHERE mt1.post_ID = wp_postmeta.post_ID AND mt1.meta_key = 'ab' LIMIT 1)\n)",
            &["wp_postmeta", "mt1"],
            a(vec![(
                "wp_postmeta",
                a(vec![
                    ("key", s("ab")),
                    ("compare_key", s("!=")),
                    ("compare", s("=")),
                    ("alias", s("wp_postmeta")),
                    ("cast", s("CHAR")),
                ]),
            )]),
        ),
        post(
            "sql_compare_key_not_in",
            l(vec![a(vec![
                ("key", l(vec![s("a"), s("b")])),
                ("compare_key", s("NOT IN")),
            ])]),
            POSTMETA_JOIN,
            " AND ( \n  NOT EXISTS (SELECT 1 FROM wp_postmeta mt1 WHERE mt1.post_ID = wp_postmeta.post_ID AND mt1.meta_key IN ('a','b') LIMIT 1)\n)",
            &["wp_postmeta", "mt1"],
            a(vec![(
                "wp_postmeta",
                a(vec![
                    ("key", l(vec![s("a"), s("b")])),
                    ("compare_key", s("NOT IN")),
                    ("compare", s("=")),
                    ("alias", s("wp_postmeta")),
                    ("cast", s("CHAR")),
                ]),
            )]),
        ),
        post(
            "sql_regexp_binary_key",
            l(vec![a(vec![
                ("key", s("^a")),
                ("compare_key", s("REGEXP")),
                ("type_key", s("BINARY")),
            ])]),
            POSTMETA_JOIN,
            " AND ( \n  CAST(wp_postmeta.meta_key AS BINARY) REGEXP BINARY '^a'\n)",
            &["wp_postmeta"],
            a(vec![(
                "wp_postmeta",
                a(vec![
                    ("key", s("^a")),
                    ("compare_key", s("REGEXP")),
                    ("type_key", s("BINARY")),
                    ("compare", s("=")),
                    ("alias", s("wp_postmeta")),
                    ("cast", s("CHAR")),
                ]),
            )]),
        ),
        post(
            "sql_or_shares_one_join",
            a(vec![
                ("relation", s("OR")),
                ("0", ab("a", "1")),
                ("1", ab("b", "2")),
            ]),
            POSTMETA_JOIN,
            " AND ( \n  ( wp_postmeta.meta_key = 'a' AND wp_postmeta.meta_value = '1' ) \n  OR \n  ( wp_postmeta.meta_key = 'b' AND wp_postmeta.meta_value = '2' )\n)",
            &["wp_postmeta"],
            a(vec![
                ("wp_postmeta", ab_compiled("a", "1", "wp_postmeta")),
                ("wp_postmeta-1", ab_compiled("b", "2", "wp_postmeta")),
            ]),
        ),
        post(
            "sql_and_same_key_negatives_share_a_join",
            a(vec![
                ("0", a(vec![("key", s("a")), ("compare", s("!="))])),
                (
                    "1",
                    a(vec![
                        ("key", s("a")),
                        ("compare", s("!=")),
                        ("value", s("x")),
                    ]),
                ),
            ]),
            POSTMETA_JOIN,
            " AND ( \n  wp_postmeta.meta_key = 'a' \n  AND \n  ( wp_postmeta.meta_key = 'a' AND wp_postmeta.meta_value != 'x' )\n)",
            &["wp_postmeta"],
            a(vec![
                (
                    "wp_postmeta",
                    compiled(
                        vec![("key", s("a")), ("compare", s("!="))],
                        "!=",
                        "=",
                        "wp_postmeta",
                        "CHAR",
                    ),
                ),
                (
                    "wp_postmeta-1",
                    compiled(
                        vec![("key", s("a")), ("compare", s("!=")), ("value", s("x"))],
                        "!=",
                        "=",
                        "wp_postmeta",
                        "CHAR",
                    ),
                ),
            ]),
        ),
        post(
            "sql_nested_three_deep",
            a(vec![
                ("relation", s("AND")),
                ("0", ab("a", "1")),
                (
                    "1",
                    a(vec![
                        ("relation", s("AND")),
                        ("0", ab("b", "2")),
                        (
                            "1",
                            a(vec![
                                ("relation", s("OR")),
                                ("0", ab("c", "3")),
                                ("1", ab("d", "4")),
                            ]),
                        ),
                    ]),
                ),
            ]),
            " INNER JOIN wp_postmeta ON ( wp_posts.ID = wp_postmeta.post_id )  INNER JOIN wp_postmeta AS mt1 ON ( wp_posts.ID = mt1.post_id )  INNER JOIN wp_postmeta AS mt2 ON ( wp_posts.ID = mt2.post_id )",
            " AND ( \n  ( wp_postmeta.meta_key = 'a' AND wp_postmeta.meta_value = '1' ) \n  AND \n  ( \n    ( mt1.meta_key = 'b' AND mt1.meta_value = '2' ) \n    AND \n    ( \n      ( mt2.meta_key = 'c' AND mt2.meta_value = '3' ) \n      OR \n      ( mt2.meta_key = 'd' AND mt2.meta_value = '4' )\n    )\n  )\n)",
            &["wp_postmeta", "mt1", "mt2"],
            a(vec![
                ("wp_postmeta", ab_compiled("a", "1", "wp_postmeta")),
                ("mt1", ab_compiled("b", "2", "mt1")),
                ("mt2", ab_compiled("c", "3", "mt2")),
                ("mt2-1", ab_compiled("d", "4", "mt2")),
            ]),
        ),
        post(
            "sql_named_clauses",
            a(vec![("first", ab("a", "1")), ("second", ab("b", "2"))]),
            " INNER JOIN wp_postmeta ON ( wp_posts.ID = wp_postmeta.post_id )  INNER JOIN wp_postmeta AS mt1 ON ( wp_posts.ID = mt1.post_id )",
            " AND ( \n  ( wp_postmeta.meta_key = 'a' AND wp_postmeta.meta_value = '1' ) \n  AND \n  ( mt1.meta_key = 'b' AND mt1.meta_value = '2' )\n)",
            &["wp_postmeta", "mt1"],
            a(vec![
                ("first", ab_compiled("a", "1", "wp_postmeta")),
                ("second", ab_compiled("b", "2", "mt1")),
            ]),
        ),
        post(
            "sql_int_value",
            l(vec![a(vec![("key", s("k")), ("value", PhpValue::Int(0))])]),
            POSTMETA_JOIN,
            " AND ( \n  ( wp_postmeta.meta_key = 'k' AND wp_postmeta.meta_value = '0' )\n)",
            &["wp_postmeta"],
            a(vec![(
                "wp_postmeta",
                compiled(
                    vec![("key", s("k")), ("value", PhpValue::Int(0))],
                    "=",
                    "=",
                    "wp_postmeta",
                    "CHAR",
                ),
            )]),
        ),
        SqlCase {
            check: "sql_not_exists_makes_every_join_left",
            query: a(vec![
                ("relation", s("OR")),
                ("0", ab("a", "1")),
                ("1", a(vec![("key", s("b")), ("compare", s("NOT EXISTS"))])),
            ]),
            ty: "comment",
            table: "wp_comments",
            column: "comment_ID",
            join: " LEFT JOIN wp_commentmeta ON ( wp_comments.comment_ID = wp_commentmeta.comment_id )  LEFT JOIN wp_commentmeta AS mt1 ON ( wp_comments.comment_ID = mt1.comment_id AND mt1.meta_key = 'b' )",
            where_: " AND ( \n  ( wp_commentmeta.meta_key = 'a' AND wp_commentmeta.meta_value = '1' ) \n  OR \n  mt1.comment_id IS NULL\n)",
            aliases: &["wp_commentmeta", "mt1"],
            clauses: a(vec![
                ("wp_commentmeta", ab_compiled("a", "1", "wp_commentmeta")),
                (
                    "mt1",
                    compiled(
                        vec![("key", s("b")), ("compare", s("NOT EXISTS"))],
                        "NOT EXISTS",
                        "=",
                        "mt1",
                        "CHAR",
                    ),
                ),
            ]),
        },
    ] {
        sql_case(q, case);
    }
}

/// The `TypeError` an outcome carries, or a description of what it carried instead.
fn type_error_of<T: std::fmt::Debug>(outcome: Result<T, QueryError>) -> String {
    match outcome {
        Err(QueryError::Type(message)) => message,
        other => format!("not a TypeError: {other:?}"),
    }
}

/// `get_sql()` of `new WP_Date_Query( $query, $column )`, as recorded.
fn date_sql(q: &dyn DateQueries, check: &str, query: PhpValue, column: &str, sql: &str) {
    let state = q
        .construct(&query, column.as_bytes())
        .unwrap_or_else(|e| panic!("query check `{check}` failed: construct: {e}"));
    let actual = q
        .get_sql(&state, &HookValue::Null)
        .unwrap_or_else(|e| panic!("query check `{check}` failed: get_sql: {e}"));
    ensure(check, actual == s(sql), || {
        format!("{actual:?}, expected {sql:?}")
    });
}

/// Runs every `WP_Date_Query` check against `q`, panicking naming the failing check. `notices` drains the
/// `_doing_it_wrong()` messages the implementation reported since it was last called.
///
/// The implementation is wired for a site as WordPress installs it: single site, nothing hooked, `wp_` tables, and
/// no `start_of_week`, `timezone_string` or `gmt_offset` option.
pub fn date_queries_suite(q: &dyn DateQueries, notices: &dyn Fn() -> Vec<String>) {
    let i = PhpValue::Int;
    let _ = notices();

    // __construct(): an empty query keeps the defaults; any other validates post_date and wraps the clause.
    let empty = q.construct(&a(vec![]), b"post_date").expect("construct");
    ensure(
        "date_construct_empty_keeps_defaults",
        empty == DateQueryState::default(),
        || format!("{empty:?}"),
    );
    let state = q
        .construct(&a(vec![("month", i(3))]), b"comment_date")
        .expect("construct");
    let clause = a(vec![
        ("month", i(3)),
        ("column", s("comment_date")),
        ("compare", s("=")),
        ("relation", s("AND")),
    ]);
    let expected = a(vec![
        ("0", clause),
        ("column", s("comment_date")),
        ("compare", s("=")),
        ("relation", s("AND")),
    ]);
    ensure(
        "date_construct_wraps_a_top_level_clause",
        state.queries == expected && state.column == s("wp_posts.post_date"),
        || format!("{state:?}"),
    );

    // sanitize_query(): numeric keys need array values (L198).
    let state = q
        .construct(
            &a(vec![("0", s("junk")), ("1", a(vec![("month", i(3))]))]),
            b"post_date",
        )
        .expect("construct");
    let PhpValue::Array(queries) = &state.queries else {
        panic!("query check `date_sanitize_drops_numeric_scalars` failed: queries are not an array")
    };
    ensure(
        "date_sanitize_drops_numeric_scalars",
        queries.len() == 4,
        || format!("{queries:?}"),
    );

    // get_sql(): units, relations, nesting, columns, ranges and the week.
    for (check, query, column, sql) in [
        (
            "date_sql_month",
            a(vec![("month", i(3))]),
            "post_date",
            " AND ( \n  MONTH( wp_posts.post_date ) = 3\n)",
        ),
        (
            "date_sql_or_relation",
            a(vec![
                ("relation", s("or")),
                ("0", a(vec![("month", i(3))])),
                ("1", a(vec![("day", i(4))])),
            ]),
            "post_date",
            " AND ( \n  MONTH( wp_posts.post_date ) = 3 \n  OR \n  DAYOFMONTH( wp_posts.post_date ) = 4\n)",
        ),
        (
            "date_sql_nested_indents",
            l(vec![l(vec![
                a(vec![("month", i(3))]),
                a(vec![("day", i(4))]),
            ])]),
            "post_date",
            " AND ( \n  ( \n    MONTH( wp_posts.post_date ) = 3 \n    AND \n    DAYOFMONTH( wp_posts.post_date ) = 4\n  )\n)",
        ),
        (
            "date_sql_clause_units_join_with_and",
            a(vec![("year", i(2026)), ("month", i(2)), ("day", i(30))]),
            "post_date",
            " AND ( \n  ( YEAR( wp_posts.post_date ) = 2026 AND MONTH( wp_posts.post_date ) = 2 AND DAYOFMONTH( wp_posts.post_date ) = 30 )\n)",
        ),
        (
            "date_sql_default_column",
            a(vec![("year", i(2026))]),
            "user_registered",
            " AND ( \n  YEAR( wp_users.user_registered ) = 2026\n)",
        ),
        (
            "date_sql_week_mode_0",
            a(vec![("week", i(12))]),
            "post_date",
            " AND ( \n  WEEK( wp_posts.post_date, 0 ) = 12\n)",
        ),
        (
            "date_sql_weekday_iso",
            a(vec![("dayofweek_iso", i(3))]),
            "post_date",
            " AND ( \n  WEEKDAY( wp_posts.post_date ) + 1 = 3\n)",
        ),
        (
            "date_sql_zero_builds_nothing",
            a(vec![("month", i(0))]),
            "post_date",
            "",
        ),
        (
            "date_sql_after_inclusive",
            a(vec![
                ("after", s("2026-03-15")),
                ("inclusive", PhpValue::Bool(true)),
            ]),
            "post_date",
            " AND ( \n  wp_posts.post_date >= '2026-03-15 00:00:00'\n)",
        ),
        (
            "date_sql_before_array_default_to_min",
            a(vec![(
                "before",
                a(vec![("year", i(2024)), ("month", i(2))]),
            )]),
            "post_date",
            " AND ( \n  wp_posts.post_date < '2024-02-01 00:00:00'\n)",
        ),
        (
            "date_sql_between",
            a(vec![
                ("hour", l(vec![i(9), i(17)])),
                ("compare", s("BETWEEN")),
            ]),
            "post_date",
            " AND ( \n  HOUR( wp_posts.post_date ) BETWEEN 9 AND 17\n)",
        ),
    ] {
        date_sql(q, check, query, column, sql);
    }

    // validate_column() (L479).
    for (column, expected) in [
        ("comment_date_gmt", "wp_comments.comment_date_gmt"),
        ("bogus", "wp_posts.post_date"),
        ("registered", "wp_posts.post_date"),
        ("foo.bar", "foo.bar"),
        ("wp_posts.post_date AND 1=1", "wp_posts.post_dateAND11"),
    ] {
        let actual = q
            .validate_column(column.as_bytes())
            .expect("validate_column");
        ensure("date_validate_column", actual == expected, || {
            format!("{column:?}: {actual:?}, expected {expected:?}")
        });
    }

    // build_value() (L823): strings for the list and range operators, ints otherwise.
    for (compare, value, expected) in [
        ("IN", l(vec![s("a"), i(2), s("3")]), Some(s("(2,3)"))),
        ("BETWEEN", i(4), Some(s("4 AND 4"))),
        ("BETWEEN", l(vec![i(1), i(2), i(3)]), None),
        ("=", PhpValue::Float(3.9), Some(i(3))),
        ("=", s("0"), Some(i(0))),
        ("=", s("3abc"), None),
        ("!=", PhpValue::Bool(true), None),
    ] {
        let actual = q.build_value(compare.as_bytes(), &value);
        ensure("date_build_value", actual == expected, || {
            format!("{compare} {value:?}: {actual:?}, expected {expected:?}")
        });
    }

    // build_mysql_datetime() (L896): the forms WordPress reads itself.
    for (datetime, max, expected) in [
        (s("2026-03"), true, "2026-03-31 23:59:59"),
        (s("2026-13"), false, "2026-13-01 00:00:00"),
        (s("2026-03-15 08:30"), true, "2026-03-15 08:30:59"),
        (
            a(vec![("year", i(2024)), ("month", i(2))]),
            true,
            "2024-02-29 23:59:59",
        ),
        (
            a(vec![("year", i(-3)), ("month", i(-2))]),
            true,
            "0003-02-28 23:59:59",
        ),
    ] {
        let actual = q
            .build_mysql_datetime(&datetime, max)
            .expect("build_mysql_datetime");
        ensure(
            "date_build_mysql_datetime",
            actual.as_deref() == Some(expected),
            || format!("{datetime:?}: {actual:?}, expected {expected:?}"),
        );
    }

    // build_time_query() (L982).
    let n = PhpValue::Null;
    for (compare, hour, minute, second, expected) in [
        (
            "IN",
            l(vec![i(9), i(10)]),
            n.clone(),
            n.clone(),
            Some("HOUR( post_date ) IN (9,10)"),
        ),
        (
            "=",
            n.clone(),
            i(5),
            n.clone(),
            Some("MINUTE( post_date ) = 5"),
        ),
        ("=", i(9), n.clone(), i(15), None),
        ("IN", s("x"), s("y"), s("z"), Some("")),
    ] {
        let actual = q
            .build_time_query(b"post_date", compare.as_bytes(), &hour, &minute, &second)
            .unwrap_or_else(|e| panic!("query check `date_build_time_query` failed: {e}"));
        ensure(
            "date_build_time_query",
            actual.as_deref() == expected.map(str::as_bytes),
            || {
                format!(
                    "{compare} {hour:?} {minute:?} {second:?}: {actual:?}, expected {expected:?}"
                )
            },
        );
    }

    // get_compare() (L261) and sanitize_relation() (L1067).
    let fresh = DateQueryState::default();
    let listed = DateQueryState {
        compare: s("IN"),
        ..DateQueryState::default()
    };
    for (state, query, expected) in [
        (&fresh, a(vec![("compare", s(">="))]), ">="),
        (&fresh, a(vec![("compare", s("in"))]), "="),
        (&listed, a(vec![("compare", s("LIKE"))]), "IN"),
    ] {
        let actual = q.get_compare(state, &query).expect("get_compare");
        ensure("date_get_compare", actual == expected.as_bytes(), || {
            format!("{query:?}: {actual:?}, expected {expected:?}")
        });
    }
    for (relation, expected) in [(s("or"), "OR"), (s("xor"), "AND"), (PhpValue::Null, "AND")] {
        let actual = q.sanitize_relation(&relation).expect("sanitize_relation");
        ensure("date_sanitize_relation", actual == expected, || {
            format!("{relation:?}: {actual:?}")
        });
    }

    // TypeErrors WordPress raises: strtoupper() of an array relation, mktime() of a non-numeric year.
    let message = type_error_of(q.sanitize_relation(&l(vec![s("OR")])));
    ensure(
        "date_type_error_relation",
        message == "strtoupper(): Argument #1 ($string) must be of type string, array given",
        || message.clone(),
    );
    let message = type_error_of(q.construct(
        &a(vec![("year", s("x")), ("month", i(2)), ("day", i(30))]),
        b"post_date",
    ));
    ensure(
        "date_type_error_year",
        message == "mktime(): Argument #6 ($year) must be of type ?int, string given",
        || message.clone(),
    );

    // Where WordPress recurses without end, an error; a deep but finite query is fine.
    let runaway = q.construct(
        &l(vec![a(vec![("month", i(3)), ("column", l(vec![s("a")]))])]),
        b"post_date",
    );
    ensure(
        "date_runaway_column_is_recursion",
        matches!(runaway, Err(QueryError::Recursion(_))),
        || format!("{runaway:?}"),
    );
    let mut deep = a(vec![("month", i(3))]);
    for _ in 0..64 {
        deep = l(vec![deep]);
    }
    let state = q.construct(&deep, b"post_date").expect("a deep query");
    let sql = match q.get_sql(&state, &HookValue::Null).expect("its SQL") {
        PhpValue::Str(sql) => String::from_utf8_lossy(&sql).into_owned(),
        other => panic!("query check `date_deep_query_builds` failed: {other:?}"),
    };
    ensure(
        "date_deep_query_builds",
        sql.contains("MONTH( wp_posts.post_date ) = 3"),
        || sql.clone(),
    );

    // Notices: an out-of-range value, then an impossible date; the SQL is still built.
    let _ = notices();
    let valid = q
        .validate_date_values(&a(vec![("month", i(13))]))
        .expect("validate_date_values");
    let raised = notices();
    ensure(
        "date_notice_out_of_range",
        !valid
            && raised
                == [
                    "Invalid value <code>13</code> for <code>month</code>. Expected value should be between <code>1</code> and <code>12</code>.",
                ],
        || format!("{valid} {raised:?}"),
    );
    date_sql(
        q,
        "date_notice_query_still_built",
        a(vec![("month", i(4)), ("day", i(31))]),
        "post_date",
        " AND ( \n  ( MONTH( wp_posts.post_date ) = 4 AND DAYOFMONTH( wp_posts.post_date ) = 31 )\n)",
    );
    let raised = notices();
    ensure(
        "date_notice_invalid_date",
        raised
            == [
                "The following values do not describe a valid date: month <code>4</code>, day <code>31</code>.",
            ],
        || format!("{raised:?}"),
    );
    let valid = q
        .validate_date_values(&a(vec![("year", i(2024)), ("month", i(2)), ("day", i(29))]))
        .expect("validate_date_values");
    let raised = notices();
    ensure("date_valid_leap_day", valid && raised.is_empty(), || {
        format!("{valid} {raised:?}")
    });
}
