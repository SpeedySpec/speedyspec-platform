//! The runtime's live ports and their values.

use std::collections::BTreeMap;
use std::fmt;

use speedyspec_admin_contracts::{AdminCall, RouteName};
use speedyspec_operation_contracts::Value;
use speedyspec_rest_contracts::RestMethod;

/// A call resolved to an admin route.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedCall {
    /// The route.
    pub route: RouteName,
    /// The HTTP method.
    pub method: RestMethod,
    /// The route's path, with parameters filled in.
    pub path: String,
    /// The query parameters.
    pub query: BTreeMap<String, Value>,
    /// The request body.
    pub body: Option<Value>,
}

/// What a route answered.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveOutcome {
    /// The HTTP status.
    pub status: u16,
    /// The response body.
    pub body: Value,
}

/// The credential a frame arrived with, as the request carried it. `Debug` never prints the secret.
#[derive(Clone, PartialEq, Eq)]
pub enum LiveCredential {
    /// A bearer token.
    Bearer(String),
    /// A `Cookie` header value.
    Cookie(String),
    /// A basic-auth credential.
    Basic(String),
    /// No credential: a signed-out frame.
    None,
}

impl fmt::Debug for LiveCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LiveCredential::Bearer(_) => "Bearer(<redacted>)",
            LiveCredential::Cookie(_) => "Cookie(<redacted>)",
            LiveCredential::Basic(_) => "Basic(<redacted>)",
            LiveCredential::None => "None",
        })
    }
}

/// Runs one resolved call as the admin route would.
pub trait LiveDispatch {
    /// Runs `call` for the frame's caller; a route that fails answers a status of 400 or more.
    fn dispatch(&self, call: &ResolvedCall, frame: &AdminCall) -> LiveOutcome;
}

/// Re-checks, before each frame, that the credential still names its user.
pub trait LiveGuard {
    /// `Ok(())` when `credential` still names `user` (`None` for signed-out frames); otherwise the status and code.
    fn recheck(&self, credential: &LiveCredential, user: Option<u64>) -> Result<(), (u16, String)>;
}
