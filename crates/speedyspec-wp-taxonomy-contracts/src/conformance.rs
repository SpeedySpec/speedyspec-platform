//! The checks every [`Taxonomies`] source passes, so the PHP-globals source and the Rust registry answer alike.

use speedyspec_php_serialize::PhpValue;

use crate::{Taxonomies, TaxonomyName, TaxonomyObject, TaxonomyState};

fn ensure(check: &str, ok: bool, detail: impl FnOnce() -> String) {
    assert!(ok, "taxonomy source check `{check}` failed: {}", detail());
}

fn s(text: &[u8]) -> PhpValue {
    PhpValue::Str(text.to_vec())
}

fn taxonomy(name: &[u8], hierarchical: bool, description: Option<&str>) -> TaxonomyObject {
    let mut state = TaxonomyState {
        name: s(name),
        hierarchical: PhpValue::Bool(hierarchical),
        ..TaxonomyState::default()
    };
    state.description = description.map_or(PhpValue::Null, |d| s(d.as_bytes()));
    TaxonomyObject {
        name: TaxonomyName::new(name),
        state,
    }
}

/// Runs every check against the sources `make` builds; `make` registers the taxonomies it is given, in order, and
/// nothing else.
pub fn taxonomies_suite(make: &dyn Fn(Vec<TaxonomyObject>) -> Box<dyn Taxonomies>) {
    let seed = vec![
        taxonomy(b"genre", true, Some("Genres")),
        taxonomy(b"category", true, None),
        taxonomy(b"123", false, Some("")),
        taxonomy(b"caf\xe9", false, Some("not UTF-8")),
    ];
    let source = make(seed.clone());

    let all = source.taxonomies().expect("taxonomies()");
    let names: Vec<&[u8]> = all.iter().map(|t| t.name.as_bytes()).collect();
    ensure(
        "registration order",
        names == [&b"genre"[..], b"category", b"123", b"caf\xe9"],
        || format!("{names:?}"),
    );
    for (got, want) in all.iter().zip(&seed) {
        ensure(
            "objects as registered",
            got.state.description == want.state.description,
            || format!("{}: {:?}", got.name, got.state.description),
        );
    }

    let found = |name: &[u8]| source.taxonomy(name).expect("taxonomy()");
    ensure("exact lookup", found(b"genre").is_some(), || {
        "genre missing".into()
    });
    ensure("case-sensitive lookup", found(b"Genre").is_none(), || {
        "Genre found".into()
    });
    ensure("missing is None", found(b"nope").is_none(), || {
        "nope found".into()
    });
    ensure("decimal name", found(b"123").is_some(), || {
        "123 missing".into()
    });
    ensure("name not UTF-8", found(b"caf\xe9").is_some(), || {
        "caf\\xe9 missing".into()
    });
    ensure(
        "lookup gives the object",
        found(b"genre").map(|t| t.state.hierarchical) == Some(PhpValue::Bool(true)),
        || "genre's hierarchical".into(),
    );

    let rows = source
        .fields(&["description", "hierarchical", "no_such_property"])
        .expect("fields()");
    let row_names: Vec<&[u8]> = rows.iter().map(|(n, _)| n.as_bytes()).collect();
    ensure("fields keep registration order", row_names == names, || {
        format!("{row_names:?}")
    });
    ensure(
        "fields: one value per field",
        rows.iter().all(|(_, v)| v.len() == 3),
        || format!("{rows:?}"),
    );
    ensure(
        "fields: a set property",
        rows[0].1[0] == Some(s(b"Genres")),
        || format!("{:?}", rows[0]),
    );
    ensure("fields: null is unset", rows[1].1[0].is_none(), || {
        format!("{:?}", rows[1])
    });
    ensure(
        "fields: an empty string is set",
        rows[2].1[0] == Some(s(b"")),
        || format!("{:?}", rows[2]),
    );
    ensure(
        "fields: false is set",
        rows[2].1[1] == Some(PhpValue::Bool(false)),
        || format!("{:?}", rows[2]),
    );
    ensure(
        "fields: an unknown property is unset",
        rows.iter().all(|(_, v)| v[2].is_none()),
        || format!("{rows:?}"),
    );

    ensure(
        "exists: registered",
        source.exists(b"genre").expect("exists()"),
        || "genre".into(),
    );
    ensure(
        "exists: decimal name",
        source.exists(b"123").expect("exists()"),
        || "123".into(),
    );
    ensure(
        "exists: case-sensitive",
        !source.exists(b"Genre").expect("exists()"),
        || "Genre".into(),
    );
    ensure(
        "exists: missing",
        !source.exists(b"nope").expect("exists()"),
        || "nope".into(),
    );
    let field = |name: &[u8], f: &str| source.field(name, f).expect("field()");
    ensure(
        "field: a set property",
        field(b"genre", "description") == Some(s(b"Genres")),
        || format!("{:?}", field(b"genre", "description")),
    );
    ensure(
        "field: false is set",
        field(b"123", "hierarchical") == Some(PhpValue::Bool(false)),
        || format!("{:?}", field(b"123", "hierarchical")),
    );
    ensure(
        "field: null is unset",
        field(b"category", "description").is_none(),
        || format!("{:?}", field(b"category", "description")),
    );
    ensure(
        "field: an unknown property",
        field(b"genre", "no_such_property").is_none(),
        || "set".into(),
    );
    ensure(
        "field: a missing taxonomy",
        field(b"nope", "description").is_none(),
        || "set".into(),
    );

    let empty = make(Vec::new());
    ensure(
        "an empty source",
        empty.taxonomies().expect("taxonomies()").is_empty(),
        || "not empty".into(),
    );
}
