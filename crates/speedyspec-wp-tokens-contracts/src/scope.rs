//! What a token may call: route patterns, an access level and the blogs it reaches.

use serde::{Deserialize, Serialize};

use crate::error::TokenError;

/// Read or write access. `Write` implies `Read`. Serialized as `"read"` / `"write"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenAccess {
    /// Calls that do not change anything.
    Read,
    /// Every call, including those that change something.
    Write,
}

/// The blogs a token reaches. Serialized as the string `"all"` or a list of blog ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BlogScope {
    /// Every blog (JSON `"all"`).
    #[serde(with = "all_word")]
    All,
    /// Only these blogs (JSON `[2, 3]`).
    Only(Vec<u64>),
}

mod all_word {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str("all")
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<(), D::Error> {
        match String::deserialize(d)?.as_str() {
            "all" => Ok(()),
            other => Err(D::Error::custom(format!(
                "expected \"all\" or a list of blog ids, got {other:?}"
            ))),
        }
    }
}

/// One grant of access. A route pattern is an exact route name (`"ss-admin-api/settings-update"`) or ends in a single
/// `*` that matches any suffix (`"ss-admin-api/settings-*"`; `"*"` alone matches every route).
///
/// The fields are public so a store can rebuild a scope; build new ones with [`TokenScope::new`], which refuses a
/// misplaced `*`. [`TokenScope::allows`] treats a pattern with a misplaced `*` as matching nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenScope {
    /// The route patterns this scope covers.
    pub routes: Vec<String>,
    /// Read or write.
    pub access: TokenAccess,
    /// The blogs it reaches.
    pub blogs: BlogScope,
}

impl TokenScope {
    /// A checked scope: refuses (`InvalidScope`) an empty pattern or one with a `*` that is not its last character.
    pub fn new(
        routes: Vec<String>,
        access: TokenAccess,
        blogs: BlogScope,
    ) -> Result<Self, TokenError> {
        if let Some(bad) = routes.iter().find(|p| !well_formed(p)) {
            return Err(TokenError::InvalidScope(bad.clone()));
        }
        Ok(Self {
            routes,
            access,
            blogs,
        })
    }

    /// Whether this scope allows calling `route` (a write call if `write`) on `blog`.
    pub fn allows(&self, route: &str, write: bool, blog: u64) -> bool {
        let access_ok = !write || self.access == TokenAccess::Write;
        let blog_ok = match &self.blogs {
            BlogScope::All => true,
            BlogScope::Only(ids) => ids.contains(&blog),
        };
        access_ok && blog_ok && self.routes.iter().any(|p| matches(p, route))
    }
}

/// Whether any of `scopes` allows the call. No scopes allow nothing.
pub fn scopes_allow(scopes: &[TokenScope], route: &str, write: bool, blog: u64) -> bool {
    scopes.iter().any(|s| s.allows(route, write, blog))
}

fn well_formed(pattern: &str) -> bool {
    !pattern.is_empty() && pattern.find('*').is_none_or(|i| i == pattern.len() - 1)
}

fn matches(pattern: &str, route: &str) -> bool {
    if !well_formed(pattern) {
        return false;
    }
    match pattern.strip_suffix('*') {
        Some(prefix) => route.starts_with(prefix),
        None => pattern == route,
    }
}
