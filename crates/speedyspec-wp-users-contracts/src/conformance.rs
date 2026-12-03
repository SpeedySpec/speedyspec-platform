//! The checks every [`RoleStore`] and [`UserRepository`] passes, so the SQL, memory and PHP implementations answer
//! alike.

use speedyspec_php_serialize::{PhpKey, PhpValue};

use crate::{Redacted, RoleStore, SiteId, User, UserChanges, UserField, UserId, UserRepository};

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

/// A row for the suites: `login`'s nicename is the login, its email `{login}@example.org`.
pub fn sample_user(id: i64, login: &[u8]) -> User {
    let mut email = login.to_vec();
    email.extend_from_slice(b"@example.org");
    User {
        id: UserId(id),
        login: login.to_vec(),
        pass: Redacted::new(b"$wp$2y$10$abcdefghijklmnopqrstuv".to_vec()),
        nicename: login.to_vec(),
        email,
        url: Vec::new(),
        registered: b"2026-01-01 00:00:00".to_vec(),
        activation_key: Redacted::default(),
        status: 0,
        display_name: login.to_vec(),
        spam: None,
        deleted: None,
        extra: Vec::new(),
    }
}

fn text(value: &[u8]) -> PhpValue {
    PhpValue::Str(value.to_vec())
}

/// The columns `wp_insert_user()` hands `$wpdb->insert()` for a new user, in `compact()`'s order then `user_login`.
pub fn sample_changes(login: &[u8]) -> UserChanges {
    let mut email = login.to_vec();
    email.extend_from_slice(b"@example.org");
    UserChanges(vec![
        (
            b"user_pass".to_vec(),
            text(b"$wp$2y$10$abcdefghijklmnopqrstuv"),
        ),
        (b"user_nicename".to_vec(), text(login)),
        (b"user_email".to_vec(), text(&email)),
        (b"user_url".to_vec(), text(b"")),
        (b"user_registered".to_vec(), text(b"2026-01-02 03:04:05")),
        (b"user_activation_key".to_vec(), text(b"")),
        (b"display_name".to_vec(), text(login)),
        (b"user_login".to_vec(), text(login)),
    ])
}

/// The write checks: insert, update, delete and the nicename lookup, over a table seeded with `rows`.
fn write_checks(make: &dyn Fn(&[User]) -> Box<dyn UserRepository>) {
    let repo = make(&[sample_user(3, b"ed"), sample_user(5, b"au")]);
    let id = repo.insert(&sample_changes(b"newbie")).expect("insert");
    ensure("insert_answers_the_new_id", id.0 > 5, || format!("{id:?}"));
    let back = repo
        .find_by(UserField::Id, id.0.to_string().as_bytes())
        .expect("find_by");
    ensure(
        "insert_answers_the_new_id",
        back.as_ref().is_some_and(|u| {
            u.login == b"newbie"
                && u.email == b"newbie@example.org"
                && u.registered == b"2026-01-02 03:04:05"
                && u.status == 0
        }),
        || format!("{back:?}"),
    );

    let changes = UserChanges(vec![(b"display_name".to_vec(), text(b"Ed O'Brien \\ x"))]);
    repo.update(UserId(3), &changes).expect("update");
    let ed = repo.find_by(UserField::Id, b"3").expect("find_by");
    let mut expected = sample_user(3, b"ed");
    expected.display_name = b"Ed O'Brien \\ x".to_vec();
    ensure(
        "update_writes_only_given_columns",
        ed.as_ref() == Some(&expected),
        || format!("{ed:?}"),
    );
    let au = repo.find_by(UserField::Id, b"5").expect("find_by");
    ensure(
        "update_writes_only_given_columns",
        au.as_ref() == Some(&sample_user(5, b"au")),
        || format!("{au:?}"),
    );

    let deleted = repo.delete(UserId(5)).expect("delete");
    let gone = repo.find_by(UserField::Id, b"5").expect("find_by");
    ensure("delete_removes_the_row", deleted && gone.is_none(), || {
        format!("{deleted} {gone:?}")
    });
    let unknown = repo.delete(UserId(99)).expect("delete");
    ensure("delete_unknown_is_false", !unknown, || "true".into());

    let mut other = sample_user(9, b"other");
    other.nicename = b"ed".to_vec();
    let repo = make(&[sample_user(3, b"ed"), other]);
    let own = repo
        .nicename_owner(b"ed", b"other")
        .expect("nicename_owner");
    ensure(
        "nicename_owner_skips_own_login",
        own == Some(UserId(3)),
        || format!("{own:?}"),
    );
    let repo = make(&[sample_user(3, b"ed")]);
    let own = repo.nicename_owner(b"ed", b"ed").expect("nicename_owner");
    ensure("nicename_owner_skips_own_login", own.is_none(), || {
        format!("{own:?}")
    });
    let none = repo
        .nicename_owner(b"nobody", b"ed")
        .expect("nicename_owner");
    ensure("nicename_owner_skips_own_login", none.is_none(), || {
        format!("{none:?}")
    });
}

fn ids(users: &[User]) -> Vec<i64> {
    let mut ids: Vec<i64> = users.iter().map(|u| u.id.0).collect();
    ids.sort();
    ids
}

/// Runs every check against repositories `make` builds, each seeded with the rows given (on a single-site table).
pub fn user_repository_suite(make: &dyn Fn(&[User]) -> Box<dyn UserRepository>) {
    // `wp_users` is utf8mb4, and `wpdb` refuses a statement with bytes that aren't valid in it, so the row checks
    // what the table can hold: four-byte UTF-8, quotes and backslashes.
    let mut binary = sample_user(7, b"bin");
    binary.display_name = "\u{cb}d \u{1f600} o'brien \\ \"q\"".as_bytes().to_vec();
    binary.url = b"https://example.org/~bin?a=1&b=%20".to_vec();
    let rows = vec![sample_user(3, b"ed"), sample_user(5, b"au"), binary.clone()];
    let repo = make(&rows);
    for (field, value) in [
        (UserField::Id, b"5".to_vec()),
        (UserField::Login, b"au".to_vec()),
        (UserField::Slug, b"au".to_vec()),
        (UserField::Email, b"au@example.org".to_vec()),
    ] {
        let found = repo.find_by(field, &value).expect("find_by");
        ensure(
            "find_by_each_field",
            found.as_ref() == Some(&rows[1]),
            || format!("{field:?}: {found:?}"),
        );
    }
    for (field, value) in [
        (UserField::Id, b"99".to_vec()),
        (UserField::Login, b"nobody".to_vec()),
        (UserField::Slug, b"nobody".to_vec()),
        (UserField::Email, b"nobody@example.org".to_vec()),
    ] {
        let found = repo.find_by(field, &value).expect("find_by");
        ensure("absent_is_none", found.is_none(), || {
            format!("{field:?}: {found:?}")
        });
    }
    let many = repo
        .find_many(&[UserId(5), UserId(99), UserId(3)])
        .expect("find_many");
    ensure("find_many_existing_only", ids(&many) == vec![3, 5], || {
        format!("{many:?}")
    });
    let none = repo
        .find_many(&[UserId(98), UserId(99)])
        .expect("find_many");
    ensure("find_many_none", none.is_empty(), || format!("{none:?}"));
    let back = repo.find_by(UserField::Id, b"7").expect("find_by");
    ensure("text_round_trip", back.as_ref() == Some(&binary), || {
        format!("{back:?}")
    });
    ensure(
        "single_site_has_no_multisite_columns",
        repo.find_by(UserField::Id, b"3")
            .expect("find_by")
            .is_some_and(|u| u.spam.is_none() && u.deleted.is_none()),
        || "spam or deleted set".into(),
    );

    let mut twin = sample_user(9, b"ed");
    twin.email = b"twin@example.org".to_vec();
    twin.nicename = b"ed-2".to_vec();
    let repo = make(&[sample_user(3, b"ed"), twin]);
    let one = repo.find_by(UserField::Login, b"ed").expect("find_by");
    ensure(
        "duplicate_login_answers_one",
        one.as_ref().is_some_and(|u| u.id.0 == 3 || u.id.0 == 9),
        || format!("{one:?}"),
    );

    write_checks(make);
}

/// The `extra` columns round-trip, for repositories over a table that has the column `plugin_col`. `make` seeds the
/// rows; each given row carries `plugin_col` in `extra`.
pub fn user_extra_columns_suite(make: &dyn Fn(&[User]) -> Box<dyn UserRepository>) {
    let mut row = sample_user(4, b"extra");
    row.extra = vec![(b"plugin_col".to_vec(), Some(b"value".to_vec()))];
    let mut null = sample_user(6, b"null");
    null.extra = vec![(b"plugin_col".to_vec(), None)];
    let repo = make(&[row.clone(), null.clone()]);
    let back = repo.find_by(UserField::Id, b"4").expect("find_by");
    ensure("extra_round_trip", back.as_ref() == Some(&row), || {
        format!("{back:?}")
    });
    let back = repo.find_by(UserField::Id, b"6").expect("find_by");
    ensure(
        "extra_null_round_trip",
        back.as_ref() == Some(&null),
        || format!("{back:?}"),
    );

    let mut changes = sample_changes(b"plugged");
    changes.0.push((b"plugin_col".to_vec(), text(b"added")));
    let id = repo.insert(&changes).expect("insert");
    let back = repo
        .find_by(UserField::Id, id.0.to_string().as_bytes())
        .expect("find_by");
    ensure(
        "insert_writes_added_columns",
        back.as_ref()
            .is_some_and(|u| u.extra == vec![(b"plugin_col".to_vec(), Some(b"added".to_vec()))]),
        || format!("{back:?}"),
    );
}

/// The multisite columns round-trip, for repositories over a table that has `spam` and `deleted`.
pub fn user_multisite_suite(make: &dyn Fn(&[User]) -> Box<dyn UserRepository>) {
    let mut row = sample_user(8, b"ms");
    row.spam = Some(1);
    row.deleted = Some(0);
    let repo = make(std::slice::from_ref(&row));
    let back = repo.find_by(UserField::Id, b"8").expect("find_by");
    ensure(
        "multisite_columns_round_trip",
        back.as_ref() == Some(&row),
        || format!("{back:?}"),
    );
}

/// MySQL's collation: logins and emails match case-insensitively, as `WHERE user_login = 'ADMIN'` does.
pub fn mysql_user_suite(make: &dyn Fn(&[User]) -> Box<dyn UserRepository>) {
    let rows = vec![sample_user(2, b"admin")];
    let repo = make(&rows);
    let login = repo.find_by(UserField::Login, b"ADMIN").expect("find_by");
    ensure(
        "login_case_insensitive",
        login.as_ref() == Some(&rows[0]),
        || format!("{login:?}"),
    );
    let email = repo
        .find_by(UserField::Email, b"Admin@Example.ORG")
        .expect("find_by");
    ensure(
        "email_case_insensitive",
        email.as_ref() == Some(&rows[0]),
        || format!("{email:?}"),
    );
    let mut other = sample_user(4, b"other");
    other.nicename = b"admin-x".to_vec();
    let repo = make(&[sample_user(2, b"admin"), other]);
    let owner = repo
        .nicename_owner(b"ADMIN", b"other")
        .expect("nicename_owner");
    ensure(
        "nicename_owner_ignores_case",
        owner == Some(UserId(2)),
        || format!("{owner:?}"),
    );
}
