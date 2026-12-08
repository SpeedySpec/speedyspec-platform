use speedyspec_wp_tokens_contracts::{
    BlogScope, TokenAccess, TokenError, TokenScope, scopes_allow,
};

fn scope(routes: &[&str], access: TokenAccess, blogs: BlogScope) -> TokenScope {
    TokenScope::new(
        routes.iter().map(|r| r.to_string()).collect(),
        access,
        blogs,
    )
    .unwrap()
}

#[test]
fn trailing_star_read_scope() {
    let s = scope(
        &["ss-admin-api/settings-*"],
        TokenAccess::Read,
        BlogScope::All,
    );
    assert!(s.allows("ss-admin-api/settings-general", false, 1));
    assert!(!s.allows("ss-admin-api/settings-general", true, 1));
}

#[test]
fn write_scope_limited_to_blogs_and_implies_read() {
    let s = scope(
        &["ss-admin-api/*"],
        TokenAccess::Write,
        BlogScope::Only(vec![2, 3]),
    );
    assert!(s.allows("ss-admin-api/router", true, 3));
    assert!(s.allows("ss-admin-api/router", false, 2));
    assert!(!s.allows("ss-admin-api/router", true, 4));
}

#[test]
fn exact_does_not_prefix_match_and_lone_star_matches_all() {
    let s = scope(
        &["ss-admin-api/settings"],
        TokenAccess::Write,
        BlogScope::All,
    );
    assert!(s.allows("ss-admin-api/settings", true, 1));
    assert!(!s.allows("ss-admin-api/settings-general", false, 1));
    let all = scope(&["*"], TokenAccess::Read, BlogScope::All);
    assert!(all.allows("anything/at-all", false, 9));
}

#[test]
fn misplaced_star_and_empty_patterns_are_refused() {
    for bad in ["ss-*-api", "*x", "a*b*", ""] {
        let e = TokenScope::new(vec![bad.into()], TokenAccess::Read, BlogScope::All).unwrap_err();
        assert_eq!(e, TokenError::InvalidScope(bad.into()));
    }
}

#[test]
fn unchecked_misplaced_star_matches_nothing() {
    let s = TokenScope {
        routes: vec!["a*b".into(), String::new()],
        access: TokenAccess::Write,
        blogs: BlogScope::All,
    };
    assert!(!s.allows("a*b", false, 1));
    assert!(!s.allows("", false, 1));
    assert!(!s.allows("axb", false, 1));
}

#[test]
fn no_scopes_allow_nothing_and_any_scope_suffices() {
    assert!(!scopes_allow(&[], "x", false, 1));
    let a = scope(&["a/*"], TokenAccess::Read, BlogScope::All);
    let b = scope(&["b/*"], TokenAccess::Write, BlogScope::All);
    assert!(scopes_allow(&[a, b], "b/x", true, 1));
}

#[test]
fn serde_shapes() {
    assert_eq!(
        serde_json::to_string(&TokenAccess::Write).unwrap(),
        "\"write\""
    );
    assert_eq!(serde_json::to_string(&BlogScope::All).unwrap(), "\"all\"");
    assert_eq!(
        serde_json::to_string(&BlogScope::Only(vec![2, 3])).unwrap(),
        "[2,3]"
    );
    assert_eq!(
        serde_json::from_str::<BlogScope>("\"all\"").unwrap(),
        BlogScope::All
    );
    assert_eq!(
        serde_json::from_str::<BlogScope>("[4]").unwrap(),
        BlogScope::Only(vec![4])
    );
    assert!(serde_json::from_str::<BlogScope>("\"some\"").is_err());
}
