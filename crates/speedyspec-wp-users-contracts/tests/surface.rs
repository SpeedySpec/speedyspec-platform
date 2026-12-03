//! The users contracts' values: `WP_Roles`' and `WP_Role`'s defaults and property order, the lenient role-set view
//! of the `{$prefix}user_roles` option, PHP's key rule for role names, object safety, and the admin shell's users,
//! auth and nonces ports, their values' redacting `Debug` and their keys.

use std::cell::RefCell;

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_users_contracts::{
    AUTHENTICATION, AuthFailure, Authentication, Capabilities, CapabilityPosts, CapabilityTerms,
    ChangeSet, Comments, Constants, Credentials, FileMods, NONCES, Nonces, Notices, ObjectMeta,
    ROLES_PROPERTIES, RoleEntry, RoleName, RoleSet, RoleState, RoleStore, Roles, RolesState,
    SESSION_CHANGES, SESSION_TOKENS, SessionChanges, SessionClaims, SessionMethod, SessionTokens,
    SignedIn, Sites, TokenIssueError, TokenRejected, Translator, USERS, UserError, UserId,
    UserLookup, Users, WpSession,
};

fn s(text: &str) -> PhpValue {
    PhpValue::Str(text.as_bytes().to_vec())
}

fn k(text: &str) -> PhpKey {
    PhpKey::Str(text.as_bytes().to_vec())
}

#[test]
fn roles_state_defaults_match_the_class() {
    assert_eq!(
        ROLES_PROPERTIES,
        [
            "roles",
            "role_objects",
            "role_names",
            "role_key",
            "use_db",
            "site_id"
        ]
    );
    let state = RolesState::default();
    assert_eq!(state.roles, PhpValue::Null);
    assert_eq!(state.role_objects, PhpValue::Array(vec![]));
    assert_eq!(state.role_names, PhpValue::Array(vec![]));
    assert_eq!(state.role_key, PhpValue::Null);
    assert_eq!(state.use_db, PhpValue::Bool(true));
    assert_eq!(state.site_id, PhpValue::Int(0));
    let keys: Vec<PhpKey> = state.properties().into_iter().map(|(key, _)| key).collect();
    assert_eq!(
        keys,
        ROLES_PROPERTIES.iter().map(|p| k(p)).collect::<Vec<_>>()
    );
}

#[test]
fn roles_state_keeps_dynamic_properties_in_order() {
    let mut state = RolesState::default();
    state.set(b"use_db", PhpValue::Bool(false));
    state.set(b"plugin_note", s("a"));
    state.set(b"other", s("b"));
    state.set(b"plugin_note", s("c"));
    assert_eq!(state.use_db, PhpValue::Bool(false));
    assert_eq!(state.get(b"plugin_note"), Some(&s("c")));
    let props = state.properties();
    assert_eq!(props[6], (k("plugin_note"), s("c")));
    assert_eq!(props[7], (k("other"), s("b")));
    assert_eq!(
        RolesState::from_properties(props.clone()).properties(),
        props
    );
    match state.to_php() {
        PhpValue::Object { class, .. } => assert_eq!(class, "WP_Roles"),
        other => panic!("not an object: {other:?}"),
    }
}

#[test]
fn role_state_matches_the_class() {
    let mut role = RoleState::default();
    assert_eq!(role.name, PhpValue::Null);
    assert_eq!(role.capabilities, PhpValue::Null);
    role.set(b"name", s("editor"));
    role.set(b"extra", PhpValue::Int(1));
    let keys: Vec<PhpKey> = role.properties().into_iter().map(|(key, _)| key).collect();
    assert_eq!(keys, vec![k("name"), k("capabilities"), k("extra")]);
    match role.to_php() {
        PhpValue::Object { class, .. } => assert_eq!(class, "WP_Role"),
        other => panic!("not an object: {other:?}"),
    }
}

#[test]
fn role_set_is_lenient() {
    assert_eq!(RoleSet::from_php(&s("not an array")), RoleSet(vec![]));
    assert_eq!(RoleSet::from_php(&PhpValue::Null), RoleSet(vec![]));
    let stored = PhpValue::Array(vec![
        (k("editor"), PhpValue::Array(vec![(k("name"), s("Editor"))])),
        (
            PhpKey::Int(7),
            PhpValue::Array(vec![(k("capabilities"), PhpValue::Array(vec![]))]),
        ),
        (k("odd"), s("a string entry")),
    ]);
    let set = RoleSet::from_php(&stored);
    assert_eq!(set.0.len(), 3);
    assert_eq!(
        set.0[0],
        (
            k("editor"),
            RoleEntry {
                name: s("Editor"),
                capabilities: PhpValue::Null
            }
        )
    );
    assert_eq!(
        set.0[1],
        (
            PhpKey::Int(7),
            RoleEntry {
                name: PhpValue::Null,
                capabilities: PhpValue::Array(vec![])
            }
        )
    );
    assert_eq!(
        set.0[2],
        (
            k("odd"),
            RoleEntry {
                name: PhpValue::Null,
                capabilities: PhpValue::Null
            }
        )
    );
}

#[test]
fn role_set_round_trips() {
    let stored = PhpValue::Array(vec![
        (
            k("administrator"),
            PhpValue::Array(vec![
                (k("name"), s("Administrator")),
                (
                    k("capabilities"),
                    PhpValue::Array(vec![
                        (k("manage_options"), PhpValue::Bool(true)),
                        (k("level_10"), PhpValue::Int(1)),
                    ]),
                ),
            ]),
        ),
        (
            k("subscriber"),
            PhpValue::Array(vec![
                (k("name"), s("Subscriber")),
                (
                    k("capabilities"),
                    PhpValue::Array(vec![(k("read"), s("1"))]),
                ),
            ]),
        ),
    ]);
    assert_eq!(RoleSet::from_php(&stored).to_php(), stored);
}

#[test]
fn role_name_key_follows_php() {
    assert_eq!(RoleName::new("123").key(), PhpKey::Int(123));
    assert_eq!(RoleName::new("0123").key(), k("0123"));
    assert_eq!(RoleName::from("editor").key(), k("editor"));
    assert_eq!(RoleName::new("caf\u{e9}").to_string(), "caf\u{e9}");
}

#[test]
fn traits_are_object_safe() {
    fn _role_store(_: &dyn RoleStore) {}
    fn _roles(_: &dyn Roles) {}
    fn _capabilities(_: &dyn Capabilities) {}
    fn _posts(_: &dyn CapabilityPosts) {}
    fn _terms(_: &dyn CapabilityTerms) {}
    fn _comments(_: &dyn Comments) {}
    fn _meta(_: &dyn ObjectMeta) {}
    fn _file_mods(_: &dyn FileMods) {}
    fn _constants(_: &dyn Constants) {}
    fn _sites(_: &dyn Sites) {}
    fn _users(_: &dyn UserLookup) {}
    fn _translator(_: &dyn Translator) {}
    fn _notices(_: &dyn Notices) {}
}

// The admin shell's users, auth and nonces ports.

const PASSWORD: &str = "hunter2-secret-password";
const VERIFIER: &str = "0123456789abcdef-verifier";
const COOKIE: &str = "wordpress_logged_in_abc=admin%7C1700000000%7Csecret-cookie-token";

fn session() -> WpSession {
    WpSession {
        verifier: VERIFIER.to_owned(),
        expiration: 1_700_000_000,
    }
}

fn signed_in() -> SignedIn {
    SignedIn {
        user: UserId(1),
        session: session(),
        set_cookies: vec![
            COOKIE.to_owned(),
            "wordpress_sec_abc=other-cookie".to_owned(),
        ],
    }
}

fn credentials() -> Credentials {
    Credentials {
        login: "admin".to_owned(),
        password: PASSWORD.to_owned(),
        remember: true,
        secure: true,
        cookies: false,
    }
}

fn claims() -> SessionClaims {
    SessionClaims {
        user: UserId(1),
        session: VERIFIER.to_owned(),
        method: SessionMethod::ApplicationPassword {
            uuid: "6f1c-uuid".to_owned(),
        },
        issued: 10,
        expires: 20,
        id: "jti-1".to_owned(),
    }
}

fn clone_debug_eq<T: Clone + std::fmt::Debug + PartialEq>(value: T) -> String {
    assert_eq!(value.clone(), value);
    format!("{value:?}")
}

struct FakeUsers(RefCell<Option<String>>);

impl Users for FakeUsers {
    fn display_name(&self, user: UserId) -> Result<Option<String>, UserError> {
        Ok((user == UserId(1)).then(|| "Admin".to_owned()))
    }
    fn user_locale(&self, _user: UserId) -> Result<String, UserError> {
        Ok("en_US".to_owned())
    }
    fn avatar_url(&self, user: UserId) -> Result<String, UserError> {
        Ok(format!("https://example.test/avatar/{}", user.0))
    }
    fn user_setting(&self, _user: UserId, name: &str) -> Result<Option<String>, UserError> {
        Ok(if name == "mfold" {
            self.0.borrow().clone()
        } else {
            None
        })
    }
    fn set_user_setting(
        &self,
        _user: UserId,
        _name: &str,
        value: Option<&str>,
    ) -> Result<bool, UserError> {
        *self.0.borrow_mut() = value.map(str::to_owned);
        Ok(true)
    }
}

struct FakeAuth;

impl Authentication for FakeAuth {
    fn sign_on(&self, credentials: &Credentials) -> Result<SignedIn, AuthFailure> {
        if credentials.password == PASSWORD {
            let mut signed = signed_in();
            if !credentials.cookies {
                signed.set_cookies.clear();
            }
            Ok(signed)
        } else {
            Err(AuthFailure {
                code: "incorrect_password".to_owned(),
                message: "The password you entered is incorrect.".to_owned(),
            })
        }
    }
    fn application_password_session(
        &self,
        user: UserId,
        _uuid: &str,
    ) -> Result<SignedIn, AuthFailure> {
        Ok(SignedIn {
            user,
            session: session(),
            set_cookies: Vec::new(),
        })
    }
    fn session_active(&self, _user: UserId, verifier: &str) -> Result<bool, UserError> {
        Ok(verifier == VERIFIER)
    }
    fn end_session(&self, _user: UserId, _verifier: &str) -> Result<(), UserError> {
        Ok(())
    }
    fn log_out(&self, _user: UserId) -> Result<Vec<String>, UserError> {
        Ok(vec!["wordpress_logged_in_abc=+; expires=0".to_owned()])
    }
    fn validate_logged_in(&self, cookie_value: &str) -> Option<UserId> {
        cookie_value.starts_with("admin|").then_some(UserId(1))
    }
    fn logged_in_cookie_name(&self) -> String {
        "wordpress_logged_in_abc".to_owned()
    }
}

struct FakeTokens;

impl SessionTokens for FakeTokens {
    fn issue(
        &self,
        signed_in: &SignedIn,
        _method: SessionMethod,
    ) -> Result<String, TokenIssueError> {
        if signed_in.user.0 == 0 {
            return Err(TokenIssueError::Random("no entropy".to_owned()));
        }
        Ok(format!("header.{}.signature", signed_in.user.0))
    }
    fn verify(&self, token: &str) -> Result<SessionClaims, TokenRejected> {
        match token.split('.').count() {
            3 if token.ends_with(".signature") => Ok(claims()),
            3 => Err(TokenRejected::Signature),
            _ => Err(TokenRejected::Malformed),
        }
    }
}

struct FakeChanges;

impl SessionChanges for FakeChanges {
    fn since(&self, cursor: &str) -> (String, ChangeSet) {
        if cursor.is_empty() {
            ("1".to_owned(), ChangeSet::Reset)
        } else {
            ("2".to_owned(), ChangeSet::Users(vec![UserId(1)]))
        }
    }
}

struct FakeNonces;

impl Nonces for FakeNonces {
    fn create(&self, action: &str) -> String {
        format!("n-{action}")
    }
    fn verify(&self, nonce: &str, action: &str) -> Option<u8> {
        (nonce == format!("n-{action}")).then_some(1)
    }
}

#[test]
fn users_port_is_object_safe() {
    let users: Box<dyn Users> = Box::new(FakeUsers(RefCell::new(None)));
    assert_eq!(
        users.display_name(UserId(1)).unwrap().as_deref(),
        Some("Admin")
    );
    assert_eq!(users.display_name(UserId(9)).unwrap(), None);
    assert_eq!(users.user_locale(UserId(1)).unwrap(), "en_US");
    assert_eq!(
        users.avatar_url(UserId(1)).unwrap(),
        "https://example.test/avatar/1"
    );
    assert!(
        users
            .set_user_setting(UserId(1), "mfold", Some("f"))
            .unwrap()
    );
    assert_eq!(
        users.user_setting(UserId(1), "mfold").unwrap().as_deref(),
        Some("f")
    );
    assert!(users.set_user_setting(UserId(1), "mfold", None).unwrap());
    assert_eq!(users.user_setting(UserId(1), "mfold").unwrap(), None);
}

#[test]
fn authentication_port_is_object_safe() {
    let auth: Box<dyn Authentication> = Box::new(FakeAuth);
    let signed = auth.sign_on(&credentials()).unwrap();
    assert_eq!(signed.user, UserId(1));
    assert!(signed.set_cookies.is_empty());
    let failure = auth
        .sign_on(&Credentials {
            password: "wrong".to_owned(),
            ..credentials()
        })
        .unwrap_err();
    assert_eq!(failure.code, "incorrect_password");
    let app = auth
        .application_password_session(UserId(2), "uuid")
        .unwrap();
    assert_eq!(app.user, UserId(2));
    assert!(auth.session_active(UserId(1), VERIFIER).unwrap());
    assert!(!auth.session_active(UserId(1), "gone").unwrap());
    auth.end_session(UserId(1), VERIFIER).unwrap();
    assert_eq!(auth.log_out(UserId(1)).unwrap().len(), 1);
    assert_eq!(auth.validate_logged_in("admin|1|x|y"), Some(UserId(1)));
    assert_eq!(auth.validate_logged_in("garbage"), None);
    assert_eq!(auth.logged_in_cookie_name(), "wordpress_logged_in_abc");
}

#[test]
fn session_tokens_port_is_object_safe() {
    let tokens: Box<dyn SessionTokens> = Box::new(FakeTokens);
    let token = tokens
        .issue(&signed_in(), SessionMethod::Password)
        .expect("issued");
    assert_eq!(tokens.verify(&token), Ok(claims()));
    let nobody = SignedIn {
        user: UserId(0),
        ..signed_in()
    };
    let failed = tokens.issue(&nobody, SessionMethod::Password);
    assert_eq!(
        failed,
        Err(TokenIssueError::Random("no entropy".to_owned()))
    );
    assert_eq!(
        failed.unwrap_err().to_string(),
        "the random source failed: no entropy"
    );
    assert_eq!(tokens.verify("a.b.forged"), Err(TokenRejected::Signature));
    assert_eq!(tokens.verify("nope"), Err(TokenRejected::Malformed));
}

#[test]
fn session_changes_port_is_object_safe() {
    let changes: Box<dyn SessionChanges> = Box::new(FakeChanges);
    assert_eq!(changes.since(""), ("1".to_owned(), ChangeSet::Reset));
    assert_eq!(
        changes.since("1"),
        ("2".to_owned(), ChangeSet::Users(vec![UserId(1)]))
    );
}

#[test]
fn nonces_port_is_object_safe() {
    let nonces: Box<dyn Nonces> = Box::new(FakeNonces);
    let nonce = nonces.create("log-out");
    assert_eq!(nonces.verify(&nonce, "log-out"), Some(1));
    assert_eq!(nonces.verify(&nonce, "other"), None);
}

#[test]
fn auth_values_are_clone_debug_and_equal() {
    clone_debug_eq(ChangeSet::Users(vec![UserId(1)]));
    clone_debug_eq(ChangeSet::Reset);
    clone_debug_eq(SessionMethod::Password);
    clone_debug_eq(SessionMethod::ApplicationPassword {
        uuid: "u".to_owned(),
    });
    for rejected in [
        TokenRejected::Malformed,
        TokenRejected::Algorithm,
        TokenRejected::Signature,
        TokenRejected::Issuer,
        TokenRejected::Audience,
        TokenRejected::Expired,
        TokenRejected::NotYetValid,
        TokenRejected::SessionEnded,
    ] {
        clone_debug_eq(rejected);
    }
    clone_debug_eq(TokenIssueError::Random("no entropy".to_owned()));
    clone_debug_eq(AuthFailure {
        code: "invalid_username".to_owned(),
        message: "Unknown username.".to_owned(),
    });
    let claims_debug = clone_debug_eq(claims());
    assert!(claims_debug.contains("jti-1"));
    let session_debug = clone_debug_eq(session());
    assert!(session_debug.contains("1700000000"));
}

#[test]
fn credentials_debug_redacts_password() {
    let debug = format!("{:?}", credentials());
    assert_eq!(credentials().clone(), credentials());
    assert!(!debug.contains(PASSWORD), "{debug}");
    assert!(debug.contains("admin"), "{debug}");
    assert!(debug.contains("remember"), "{debug}");
}

#[test]
fn signed_in_debug_redacts_cookies() {
    let signed = signed_in();
    assert_eq!(signed.clone(), signed);
    let debug = format!("{signed:?}");
    for cookie in &signed.set_cookies {
        assert!(!debug.contains(cookie.as_str()), "{debug}");
    }
    assert!(!debug.contains("secret-cookie-token"), "{debug}");
    assert!(!debug.contains("other-cookie"), "{debug}");
    assert!(!debug.contains(VERIFIER), "{debug}");
    assert!(debug.contains("UserId(1)"), "{debug}");
}

#[test]
fn session_verifier_never_prints() {
    assert!(!format!("{:?}", session()).contains(VERIFIER));
    assert!(!format!("{:?}", claims()).contains(VERIFIER));
}

#[test]
fn admin_shell_keys_are_the_container_names() {
    assert_eq!(USERS, "SpeedySpec\\WpUsers\\Users");
    assert_eq!(AUTHENTICATION, "SpeedySpec\\WpUsers\\Authentication");
    assert_eq!(SESSION_CHANGES, "SpeedySpec\\WpUsers\\SessionChanges");
    assert_eq!(SESSION_TOKENS, "SpeedySpec\\WpUsers\\SessionTokens");
    assert_eq!(NONCES, "SpeedySpec\\WpUsers\\Nonces");
}
