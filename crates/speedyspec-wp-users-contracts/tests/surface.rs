//! The users contracts' values: `WP_Roles`' and `WP_Role`'s defaults and property order, the lenient role-set view
//! of the `{$prefix}user_roles` option, PHP's key rule for role names, and object safety.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_users_contracts::{
    Capabilities, CapabilityPosts, CapabilityTerms, Comments, Constants, FileMods, Notices,
    ObjectMeta, ROLES_PROPERTIES, RoleEntry, RoleName, RoleSet, RoleState, RoleStore, Roles,
    RolesState, Sites, Translator, UserLookup,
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
