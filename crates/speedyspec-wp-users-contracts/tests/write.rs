//! The write half of the users contracts: keys, object safety, redaction and `UserChanges`.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_users_contracts::{
    ADMIN_NOTICES, AUTH_COOKIE_REFRESH, AdminNotices, AuthCookieRefresh, ERROR_OBJECTS,
    ErrorObjects, LINKS, LOCALES, Links, Locales, MAILER, META_REGISTRATION, Mailer,
    MetaRegistration, NEW_USER_NOTIFICATION, NewUserNotification, PASSWORD_SETTER, PASSWORDS,
    PasswordSetter, Passwords, REQUEST_VALUES, RequestValues, URLS, USER_POSTS, USER_WRITES, Urls,
    UserChanges, UserPosts, UserState, UserWrites,
};

fn s(text: &str) -> PhpValue {
    PhpValue::Str(text.as_bytes().to_vec())
}

fn k(text: &str) -> PhpKey {
    PhpKey::Str(text.as_bytes().to_vec())
}

/// Neither secret shows, as text or as a `PhpValue`'s bytes; the login does.
fn assert_redacted(text: &str) {
    for secret in ["secret", "keyvalue"] {
        assert!(!text.contains(secret), "{text}");
        assert!(!text.contains(&format!("{:?}", s(secret))), "{text}");
    }
    assert!(text.contains("Redacted(..)"), "{text}");
    assert!(text.contains(&format!("{:?}", s("ann"))), "{text}");
}

#[test]
fn keys_name_their_traits() {
    for (key, name) in [
        (USER_WRITES, "UserWrites"),
        (PASSWORD_SETTER, "PasswordSetter"),
        (PASSWORDS, "Passwords"),
        (MAILER, "Mailer"),
        (LINKS, "Links"),
        (USER_POSTS, "UserPosts"),
        (LOCALES, "Locales"),
        (URLS, "Urls"),
        (ERROR_OBJECTS, "ErrorObjects"),
        (REQUEST_VALUES, "RequestValues"),
        (ADMIN_NOTICES, "AdminNotices"),
        (META_REGISTRATION, "MetaRegistration"),
        (AUTH_COOKIE_REFRESH, "AuthCookieRefresh"),
        (NEW_USER_NOTIFICATION, "NewUserNotification"),
    ] {
        assert_eq!(key, format!("SpeedySpec\\WpUsers\\{name}"));
    }
}

#[test]
fn traits_are_object_safe() {
    fn takes(
        _: Option<Box<dyn UserWrites>>,
        _: Option<Box<dyn PasswordSetter>>,
        _: Option<Box<dyn Passwords>>,
        _: Option<Box<dyn Mailer>>,
        _: Option<Box<dyn Links>>,
        _: Option<Box<dyn UserPosts>>,
        _: Option<Box<dyn Locales>>,
    ) {
    }
    fn takes_more(
        _: Option<Box<dyn Urls>>,
        _: Option<Box<dyn ErrorObjects>>,
        _: Option<Box<dyn RequestValues>>,
        _: Option<Box<dyn AdminNotices>>,
        _: Option<Box<dyn MetaRegistration>>,
        _: Option<Box<dyn AuthCookieRefresh>>,
        _: Option<Box<dyn NewUserNotification>>,
    ) {
    }
    takes(None, None, None, None, None, None, None);
    takes_more(None, None, None, None, None, None, None);
}

#[test]
fn changes_debug_redacts() {
    let changes = UserChanges(vec![
        (b"user_login".to_vec(), s("ann")),
        (b"user_pass".to_vec(), s("secret")),
        (b"user_activation_key".to_vec(), s("keyvalue")),
    ]);
    let text = format!("{changes:?}");
    assert_redacted(&text);
}

#[test]
fn state_debug_redacts() {
    let state = UserState {
        data: PhpValue::Object {
            class: "stdClass".into(),
            properties: vec![
                (k("user_login"), s("ann")),
                (k("user_pass"), s("secret")),
                (k("user_activation_key"), s("keyvalue")),
            ],
        },
        ..UserState::default()
    };
    let text = format!("{state:?}");
    assert_redacted(&text);
}

#[test]
fn changes_from_php() {
    let array = PhpValue::Array(vec![
        (k("user_pass"), s("x")),
        (k("user_login"), s("ann")),
        (PhpKey::Int(3), s("three")),
    ]);
    let changes = UserChanges::from_php(&array).expect("an array");
    assert_eq!(
        changes.0.iter().map(|(c, _)| c.clone()).collect::<Vec<_>>(),
        vec![b"user_pass".to_vec(), b"user_login".to_vec(), b"3".to_vec()]
    );
    assert!(UserChanges::from_php(&s("ann")).is_none());
}
