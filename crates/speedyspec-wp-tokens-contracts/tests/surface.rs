use speedyspec_wp_tokens_contracts::{
    API_TOKENS, ApiToken, ApiTokens, IssuedToken, TOKEN_PREFIX, TokenError, TokenId, TokenRejected,
    TokenScope, TokenSecret, VerifiedToken,
};
use speedyspec_wp_users_contracts::UserId;

#[test]
fn key_and_prefix() {
    assert_eq!(API_TOKENS, "SpeedySpec\\WpTokens\\ApiTokens");
    assert_eq!(TOKEN_PREFIX, "sst_");
}

struct Fake;

impl ApiTokens for Fake {
    fn issue(
        &self,
        user: UserId,
        name: &str,
        scopes: &[TokenScope],
        _expires: Option<i64>,
    ) -> Result<IssuedToken, TokenError> {
        Ok(IssuedToken {
            secret: TokenSecret::new(format!("{TOKEN_PREFIX}x")),
            token: ApiToken {
                id: TokenId::new("id"),
                user,
                name: name.into(),
                scopes: scopes.to_vec(),
                created: 0,
                expires: None,
                last_used: None,
            },
        })
    }
    fn verify(&self, secret: &str) -> Result<VerifiedToken, TokenRejected> {
        if secret.starts_with(TOKEN_PREFIX) {
            Err(TokenRejected::Unknown)
        } else {
            Err(TokenRejected::Malformed)
        }
    }
    fn revoke(&self, _id: &TokenId) -> Result<bool, TokenError> {
        Ok(false)
    }
    fn list(&self, _user: UserId) -> Result<Vec<ApiToken>, TokenError> {
        Ok(vec![])
    }
}

#[test]
fn the_port_is_object_safe_and_implementable() {
    let p: &dyn ApiTokens = &Fake;
    assert_eq!(p.verify("nope").unwrap_err(), TokenRejected::Malformed);
    assert_eq!(p.verify("sst_a").unwrap_err(), TokenRejected::Unknown);
    assert!(!p.revoke(&TokenId::new("id")).unwrap());
    assert!(p.list(UserId(1)).unwrap().is_empty());
    assert_eq!(p.issue(UserId(1), "n", &[], None).unwrap().token.name, "n");
}
