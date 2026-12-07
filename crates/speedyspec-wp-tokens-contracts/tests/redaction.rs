use speedyspec_wp_tokens_contracts::{
    ApiToken, IssuedToken, TokenError, TokenId, TokenRejected, TokenSecret,
};
use speedyspec_wp_users_contracts::UserId;

const SECRET: &str = "sst_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

#[test]
fn debug_never_contains_the_secret() {
    let issued = IssuedToken {
        secret: TokenSecret::new(SECRET.into()),
        token: ApiToken {
            id: TokenId::new("0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f"),
            user: UserId(7),
            name: "ci".into(),
            scopes: vec![],
            created: 1,
            expires: None,
            last_used: None,
        },
    };
    let d = format!("{issued:?}");
    assert!(!d.contains(SECRET) && !d.contains("AAAA"));
    assert!(d.contains("secret: ***") && d.contains("ci"));
    assert_eq!(issued.secret.expose(), SECRET);
    assert_eq!(format!("{:?}", issued.secret), "TokenSecret(***)");
}

#[test]
fn errors_show_exactly_their_description() {
    let e = TokenError::Storage("token store unavailable");
    assert_eq!(e.to_string(), "storage failed: token store unavailable");
    assert_eq!(format!("{e:?}"), "Storage(\"token store unavailable\")");
    assert_eq!(
        TokenError::Hook("hook failed").to_string(),
        "hook failed: hook failed"
    );
    assert_eq!(TokenRejected::Expired.to_string(), "token has expired");
    let _: &dyn std::error::Error = &TokenRejected::Revoked;
}
