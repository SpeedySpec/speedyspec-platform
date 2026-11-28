//! The checks every query implementation passes, so the server's and a PHP twin's answers agree.
//!
//! The `WP_Meta_Query` cases are WordPress 7.2-RC2's own answers, recorded with their exact SQL (the server's
//! compat/meta-query recording). The `WP_Date_Query` suite holds no cases yet: they arrive with its
//! implementation, in a later release of this crate. Until then it only proves that the implementation can be
//! driven through its trait object.

use speedyspec_php_serialize::semantics::is_integer_key;
use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{DateQueries, MetaQueries, MetaQueryState, QueryError};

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

fn sql_case(q: &dyn MetaQueries, case: SqlCase) {
    let mut state = built(q, &case.query);
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        case.ty,
        case.table,
        case.column,
        &HookValue::Null,
    );
    let sql = match sql {
        Ok(Some(sql)) => sql,
        other => panic!(
            "query check `{}` failed: get_sql() gave {other:?}",
            case.check
        ),
    };
    ensure(case.check, sql.join == case.join, || {
        format!("join {:?}, expected {:?}", sql.join, case.join)
    });
    ensure(case.check, sql.where_ == case.where_, || {
        format!("where {:?}, expected {:?}", sql.where_, case.where_)
    });
    ensure(case.check, state.table_aliases == case.aliases, || {
        format!(
            "table aliases {:?}, expected {:?}",
            state.table_aliases, case.aliases
        )
    });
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

    // A type without a meta table: get_sql() is WordPress's false, and the state keeps its tables unset.
    let mut state = built(q, &l(vec![a(vec![("key", s("a")), ("value", s("1"))])]));
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        "nonexistent",
        "wp_x",
        "ID",
        &HookValue::Null,
    );
    ensure(
        "get_sql_without_meta_table",
        matches!(sql, Ok(None)),
        || format!("{sql:?}"),
    );
    ensure(
        "get_sql_without_meta_table",
        state.meta_table.is_none(),
        || format!("{state:?}"),
    );

    // An empty query: no join and no where, but the tables are set.
    let mut state = built(q, &a(vec![("relation", s("OR"))]));
    ensure(
        "construct_relation_only",
        state.relation.as_deref() == Some("OR"),
        || format!("{state:?}"),
    );
    let sql = q.get_sql(
        &mut state,
        &HookValue::Null,
        "post",
        "wp_posts",
        "ID",
        &HookValue::Null,
    );
    ensure(
        "get_sql_empty",
        matches!(&sql, Ok(Some(m)) if m.join.is_empty() && m.where_.is_empty()),
        || format!("{sql:?}"),
    );
    ensure(
        "get_sql_empty",
        state.meta_id_column.as_deref() == Some("post_id"),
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
        state.relation.as_deref() == Some("AND"),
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

    let relation = a(vec![
        ("relation", l(vec![s("OR")])),
        ("0", a(vec![("key", s("a")), ("value", s("1"))])),
    ]);
    type_error(
        "construct_array_relation",
        q.construct(&relation).map(|_| String::new()),
        strtoupper,
    );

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
        "post",
        "wp_posts",
        "ID",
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
        "post",
        "wp_posts",
        "ID",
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
        "post",
        "wp_posts",
        "ID",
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
        "post",
        "wp_posts",
        "ID",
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
        matches!(&alias, Ok(Some(a)) if a == "wp_postmeta"),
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
        "7",
    );
    let sql = sql.unwrap_or_else(|e| panic!("query check `get_sql_for_clause` failed: {e}"));
    ensure(
        "get_sql_for_clause",
        sql.join == [" INNER JOIN wp_postmeta AS mt1 ON ( wp_posts.ID = mt1.post_id )"],
        || format!("{:?}", sql.join),
    );
    ensure(
        "get_sql_for_clause",
        sql.where_ == ["( mt1.meta_key = 'b' AND mt1.meta_value IN ('1','2') )"],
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

/// The constructor and `sanitize_query()`.
fn construct_cases(q: &dyn MetaQueries) {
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
        state.relation.as_deref() == Some("AND"),
        || format!("{state:?}"),
    );
    ensure(
        "construct_single_clause_is_or",
        !state.has_or_relation,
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
    ensure(
        "construct_lowercase_or",
        state.relation.as_deref() == Some("OR"),
        || format!("{state:?}"),
    );
    ensure("construct_lowercase_or", state.has_or_relation, || {
        format!("{state:?}")
    });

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

/// Runs every `WP_Date_Query` check against `q`, panicking naming the failing check.
///
/// Holds no cases yet: they arrive with the implementation.
pub fn date_queries_suite(q: &dyn DateQueries) {
    let _ = q;
}
