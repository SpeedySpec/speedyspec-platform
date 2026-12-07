//! The JSON-RPC 2.0 values of one frame.

use std::collections::BTreeMap;
use std::fmt;

use indexmap::IndexMap;
use speedyspec_operation_contracts::Value;
use speedyspec_rest_contracts::RestMethod;

/// A JSON-RPC request id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RpcId {
    /// A number id.
    Number(i64),
    /// A string id.
    String(String),
    /// A null id, as an error answers a request whose id could not be read.
    Null,
}

impl RpcId {
    fn to_value(&self) -> Value {
        match self {
            RpcId::Number(n) => Value::Int(*n),
            RpcId::String(s) => Value::String(s.clone()),
            RpcId::Null => Value::Null,
        }
    }
}

/// What a call asks of its route, from the `params` object.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LiveParams {
    /// The HTTP method; the route's default when `None`.
    pub method: Option<RestMethod>,
    /// The route's path parameters.
    pub path: BTreeMap<String, String>,
    /// The query parameters.
    pub query: BTreeMap<String, Value>,
    /// The request body.
    pub body: Option<Value>,
    /// The member site the call names; accepted and ignored until multisite lands.
    pub site: Option<String>,
}

/// One JSON-RPC call.
#[derive(Clone, PartialEq)]
pub struct RpcCall {
    /// The id; `None` makes the call a notification, which is never answered.
    pub id: Option<RpcId>,
    /// The route name.
    pub method: String,
    /// The call's parameters.
    pub params: LiveParams,
}

impl fmt::Debug for RpcCall {
    /// Prints the method and id; the parameters can hold secrets and never print.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RpcCall")
            .field("id", &self.id)
            .field("method", &self.method)
            .field("params", &"<redacted>")
            .finish()
    }
}

/// A JSON-RPC error object.
#[derive(Clone, Debug, PartialEq)]
pub struct RpcError {
    /// The error code; see [`crate::codes`].
    pub code: i64,
    /// A short description.
    pub message: String,
    /// Extra detail, omitted from the reply when `None`.
    pub data: Option<Value>,
}

/// One JSON-RPC reply.
#[derive(Clone, Debug, PartialEq)]
pub enum RpcReply {
    /// The call succeeded.
    Result {
        /// The call's id.
        id: RpcId,
        /// The result.
        result: Value,
    },
    /// The call failed.
    Error {
        /// The call's id, or [`RpcId::Null`].
        id: RpcId,
        /// The error.
        error: RpcError,
    },
}

impl RpcReply {
    /// The reply as `{"jsonrpc":"2.0","id":...,"result"|"error":...}`.
    pub fn to_value(&self) -> Value {
        let mut map = IndexMap::new();
        map.insert("jsonrpc".to_owned(), Value::String("2.0".to_owned()));
        match self {
            RpcReply::Result { id, result } => {
                map.insert("id".to_owned(), id.to_value());
                map.insert("result".to_owned(), result.clone());
            }
            RpcReply::Error { id, error } => {
                map.insert("id".to_owned(), id.to_value());
                let mut e = IndexMap::new();
                e.insert("code".to_owned(), Value::Int(error.code));
                e.insert("message".to_owned(), Value::String(error.message.clone()));
                if let Some(data) = &error.data {
                    e.insert("data".to_owned(), data.clone());
                }
                map.insert("error".to_owned(), Value::Map(e));
            }
        }
        Value::Map(map)
    }
}

/// One received frame: a single call or a batch. A call that failed to parse carries the error to answer with.
#[derive(Clone, Debug, PartialEq)]
pub enum Frame {
    /// A single call.
    Single(Result<RpcCall, (RpcId, RpcError)>),
    /// A batch of calls, answered together.
    Batch(Vec<Result<RpcCall, (RpcId, RpcError)>>),
}
