//! The checks every [`RoleStore`] passes, so the option store, a memory store and a PHP one answer alike.

use speedyspec_php_serialize::{PhpKey, PhpValue};

use crate::{RoleStore, SiteId};

fn ensure(check: &str, ok: bool, detail: impl FnOnce() -> String) {
    assert!(ok, "role store check `{check}` failed: {}", detail());
}

fn k(text: &str) -> PhpKey {
    PhpKey::Str(text.as_bytes().to_vec())
}

/// Runs every check against fresh stores `make` builds, each holding nothing.
pub fn role_store_suite(make: &dyn Fn() -> Box<dyn RoleStore>) {
    let store = make();
    let absent = store.load(SiteId(1), b"wp_user_roles").expect("load");
    ensure(
        "absent_is_empty_array",
        absent == PhpValue::Array(vec![]),
        || format!("{absent:?}"),
    );

    let roles = PhpValue::Array(vec![
        (
            k("editor"),
            PhpValue::Array(vec![
                (k("name"), PhpValue::Str(b"Editor".to_vec())),
                (
                    k("capabilities"),
                    PhpValue::Array(vec![
                        (k("edit_posts"), PhpValue::Bool(true)),
                        (k("level_7"), PhpValue::Int(1)),
                        (k("read"), PhpValue::Str(b"1".to_vec())),
                    ]),
                ),
            ]),
        ),
        (PhpKey::Int(5), PhpValue::Array(vec![])),
    ]);
    store
        .save(SiteId(1), b"wp_user_roles", &roles, Some(true))
        .expect("save");
    let back = store.load(SiteId(1), b"wp_user_roles").expect("load");
    ensure("round_trip", back == roles, || format!("{back:?}"));

    let other = store.load(SiteId(2), b"wp_user_roles").expect("load");
    ensure("sites_are_apart", other == PhpValue::Array(vec![]), || {
        format!("{other:?}")
    });

    store
        .save(SiteId(2), b"wp_2_user_roles", &PhpValue::Null, None)
        .expect("save");
    let null = store.load(SiteId(2), b"wp_2_user_roles").expect("load");
    ensure("null_kept", null == PhpValue::Null, || format!("{null:?}"));
    let first = store.load(SiteId(1), b"wp_user_roles").expect("load");
    ensure("other_site_untouched", first == roles, || {
        format!("{first:?}")
    });
}
