//! Admin routes: plain Rust handlers and operation-backed routes under [`crate::NAMESPACE`].

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use speedyspec_operation_contracts::Value;
use speedyspec_rest_contracts::{RestMethod, header_key};

use crate::{AdminError, RouteName};

/// One call of an admin route, from any transport.
#[derive(Clone, Debug, PartialEq)]
pub struct AdminCall {
    pub route: RouteName,
    pub method: RestMethod,
    pub path_params: BTreeMap<String, Value>,
    pub query: BTreeMap<String, Value>,
    pub body: Value,
    pub user: Option<u64>,
    /// The request's headers, names lower-case with `-` written as `_`, as `WP_REST_Request` stores them.
    pub headers: BTreeMap<String, Vec<String>>,
    /// The request body as sent (a screen post reads it form-encoded).
    pub raw_body: Vec<u8>,
}

impl AdminCall {
    /// The first value of header `name` (any case, `-` or `_`).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&header_key(name))
            .and_then(|values| values.first())
            .map(String::as_str)
    }
}

/// An admin route's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct AdminReply {
    pub status: u16,
    pub body: Value,
    pub headers: Vec<(String, String)>,
}

impl AdminReply {
    /// A 200 with `body`.
    pub fn ok(body: Value) -> AdminReply {
        AdminReply {
            status: 200,
            body,
            headers: Vec::new(),
        }
    }
}

/// A route answered by Rust alone: no hooks, no PHP.
pub trait PlainRouteHandler {
    fn handle(&self, call: &AdminCall) -> Result<AdminReply, AdminError>;
}

/// How a route is answered.
#[derive(Clone)]
pub enum RouteHandler {
    Plain(Rc<dyn PlainRouteHandler>),
    /// The unified operation API's operation of this name.
    Operation(String),
}

impl fmt::Debug for RouteHandler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RouteHandler::Plain(_) => f.write_str("Plain(..)"),
            RouteHandler::Operation(name) => f.debug_tuple("Operation").field(name).finish(),
        }
    }
}

/// A registered admin route.
#[derive(Clone, Debug)]
pub struct AdminRoute {
    pub name: RouteName,
    /// A regular expression relative to the namespace, starting with `/`: `/terms/(?P<id>\d+)`.
    pub route: String,
    pub methods: Vec<RestMethod>,
    pub handler: RouteHandler,
    /// The capability a plain route's caller needs, checked before the handler runs (WordPress's
    /// `permission_callback` with `current_user_can()`); `None` serves everyone. A caller without it gets
    /// `rest_forbidden`: 401 when signed out, 403 otherwise. An operation route's own permission is the
    /// operation's.
    pub capability: Option<String>,
    /// The WordPress hooks the route fires, as its reference does.
    pub hooks: Vec<String>,
}
