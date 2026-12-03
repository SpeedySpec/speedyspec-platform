//! The users module's values: `WP_User`'s defaults and property order, the redacted secrets, the lookup fields, the
//! default bodies phase 1's traits gained, and object safety.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;
use speedyspec_wp_users_contracts::{
    CacheCleaners, Capabilities, Constants, Formatting, Microtime, Notices, Redacted, SiteFacts,
    Sites, USER_COLUMNS, USER_PROPERTIES, User, UserByField, UserById, UserCacheWarmer, UserError,
    UserField, UserId, UserLookup, UserRepository, UserState, UserWriteError, Users,
};

fn s(text: &str) -> PhpValue {
    PhpValue::Str(text.as_bytes().to_vec())
}

fn user() -> User {
    User {
        id: UserId(5),
        login: b"ed".to_vec(),
        pass: Redacted::new(b"$wp$2y$10$secret".to_vec()),
        nicename: b"ed".to_vec(),
        email: b"ed@example.org".to_vec(),
        url: Vec::new(),
        registered: b"0000-00-00 00:00:00".to_vec(),
        activation_key: Redacted::new(b"1700000000:$generic$key".to_vec()),
        status: 0,
        display_name: b"Ed".to_vec(),
        spam: None,
        deleted: None,
        extra: Vec::new(),
    }
}

#[test]
fn user_state_defaults_match_the_class() {
    assert_eq!(
        USER_PROPERTIES,
        [
            "data", "ID", "caps", "cap_key", "roles", "allcaps", "filter", "site_id"
        ]
    );
    let state = UserState::default();
    assert_eq!(state.data, PhpValue::Null);
    assert_eq!(state.id, PhpValue::Int(0));
    assert_eq!(state.caps, PhpValue::Array(vec![]));
    assert_eq!(state.cap_key, PhpValue::Null);
    assert_eq!(state.roles, PhpValue::Array(vec![]));
    assert_eq!(state.allcaps, PhpValue::Array(vec![]));
    assert_eq!(state.filter, PhpValue::Null);
    assert_eq!(state.site_id, PhpValue::Int(0));
    let keys: Vec<PhpKey> = state.properties().into_iter().map(|(key, _)| key).collect();
    assert_eq!(
        keys,
        USER_PROPERTIES
            .iter()
            .map(|p| PhpKey::Str(p.as_bytes().to_vec()))
            .collect::<Vec<_>>()
    );

    let mut state = UserState::default();
    state.set(b"ID", PhpValue::Int(5));
    state.set(b"user_level", PhpValue::Int(7));
    assert_eq!(state.get(b"ID"), Some(&PhpValue::Int(5)));
    assert_eq!(state.get(b"user_level"), Some(&PhpValue::Int(7)));
    assert_eq!(state.get(b"missing"), None);
    match state.to_php() {
        PhpValue::Object { class, properties } => {
            assert_eq!(class, "WP_User");
            assert_eq!(properties.len(), 9);
            assert_eq!(
                properties.last(),
                Some(&(PhpKey::Str(b"user_level".to_vec()), PhpValue::Int(7)))
            );
        }
        other => panic!("not an object: {other:?}"),
    }
    let back = UserState::from_properties(state.properties());
    assert_eq!(back, state);
}

#[test]
fn user_debug_redacts_pass_and_key() {
    let user = user();
    let shown = format!("{user:?}");
    assert!(!shown.contains("secret"), "{shown}");
    assert!(!shown.contains("$generic$key"), "{shown}");
    assert!(shown.contains("Redacted(..)"), "{shown}");
    assert_eq!(user.pass.expose(), b"$wp$2y$10$secret");
    assert_eq!(
        USER_COLUMNS,
        [
            "ID",
            "user_login",
            "user_pass",
            "user_nicename",
            "user_email",
            "user_url",
            "user_registered",
            "user_activation_key",
            "user_status",
            "display_name"
        ]
    );
}

#[test]
fn user_field_columns_and_groups() {
    assert_eq!(UserField::Id.column(), "ID");
    assert_eq!(UserField::Slug.column(), "user_nicename");
    assert_eq!(UserField::Email.column(), "user_email");
    assert_eq!(UserField::Login.column(), "user_login");
    assert_eq!(UserField::Id.cache_group(), None);
    assert_eq!(UserField::Slug.cache_group(), Some("userslugs"));
    assert_eq!(UserField::Email.cache_group(), Some("useremail"));
    assert_eq!(UserField::Login.cache_group(), Some("userlogins"));
}

/// Implements only phase 1's methods, so the new ones must have default bodies.
struct Phase1;

impl Sites for Phase1 {
    fn is_multisite(&self) -> Result<bool, UserError> {
        Ok(false)
    }
    fn current_blog_id(&self) -> Result<u64, UserError> {
        Ok(1)
    }
    fn blog_prefix(&self, site: u64) -> Result<Vec<u8>, UserError> {
        Ok(if site == 1 {
            b"wp_".to_vec()
        } else {
            format!("wp_{site}_").into_bytes()
        })
    }
    fn blog_option(&self, _: u64, _: &[u8], default: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(default.clone())
    }
    fn update_blog_option(&self, _: u64, _: &[u8], _: &PhpValue) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl Constants for Phase1 {
    fn is_true(&self, _: &str) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl Notices for Phase1 {
    fn doing_it_wrong(&self, _: &str, _: &str, _: &str) -> Result<(), UserError> {
        Ok(())
    }
    fn deprecated_function(&self, _: &str, _: &str, _: &str) -> Result<(), UserError> {
        Ok(())
    }
    fn deprecated_hook(&self, _: &str, _: &str, _: &str) -> Result<(), UserError> {
        Ok(())
    }
}

impl UserLookup for Phase1 {
    fn user_login(&self, _: &PhpValue) -> Result<Option<Vec<u8>>, UserError> {
        Ok(None)
    }
    fn has_cap(&self, _: &PhpValue, _: &[u8]) -> Result<bool, UserError> {
        Ok(false)
    }
    fn user_can(&self, _: &PhpValue, _: &[u8]) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl Capabilities for Phase1 {
    fn map_meta_cap(
        &self,
        _: &PhpValue,
        _: &PhpValue,
        _: &[HookValue],
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
    fn is_super_admin(&self, _: &PhpValue) -> Result<bool, UserError> {
        Ok(true)
    }
}

#[test]
fn new_trait_methods_have_defaults() {
    let p = Phase1;
    assert_eq!(p.base_prefix().unwrap(), b"wp_");
    assert!(!p.switch_to_blog(&PhpValue::Int(2)).unwrap());
    // The raw site id, as WordPress's switch_to_blog() takes it.
    assert!(!p.switch_to_blog(&s("abc")).unwrap());
    assert!(!p.restore_current_blog().unwrap());
    assert_eq!(p.site(2).unwrap(), None);
    assert_eq!(p.sites(&[1, 2], true).unwrap(), Vec::<SiteFacts>::new());
    assert!(!p.is_defined("MULTISITE").unwrap());
    p.deprecated_argument("WP_User->id", "2.1.0", "x").unwrap();
    assert_eq!(p.current_user_id().unwrap(), 0);
    assert_eq!(p.current_user().unwrap(), HookValue::Null);
    // Fail closed: the user checks deny until an implementation answers them.
    let cap = s("edit_posts");
    assert!(!Capabilities::user_can(&p, &HookValue::Int(1), &cap, &[]).unwrap());
    assert!(!Capabilities::author_can(&p, &HookValue::Int(1), &cap, &[]).unwrap());
    assert!(
        !Capabilities::user_can_for_site(&p, &HookValue::Int(1), &PhpValue::Int(1), &cap, &[])
            .unwrap()
    );
}

#[test]
fn user_write_error_is_a_value() {
    let e = UserWriteError {
        code: "user_does_not_exist".into(),
        message: "That user does not exist.".into(),
        data: PhpValue::Null,
    };
    assert_eq!(e.clone(), e);
}

#[test]
fn traits_are_object_safe() {
    let _: Option<&dyn UserRepository> = None;
    let _: Option<&dyn Users> = None;
    let _: Option<&dyn UserById> = None;
    let _: Option<&dyn UserByField> = None;
    let _: Option<&dyn UserCacheWarmer> = None;
    let _: Option<&dyn Formatting> = None;
    let _: Option<&dyn Microtime> = None;
    let _: Option<&dyn CacheCleaners> = None;
}
