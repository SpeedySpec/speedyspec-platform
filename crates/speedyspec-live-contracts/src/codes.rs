//! JSON-RPC 2.0 error codes, and SpeedySpec's own in the implementation-defined range.

/// Invalid JSON was received.
pub const PARSE_ERROR: i64 = -32700;
/// The JSON is not a valid request object.
pub const INVALID_REQUEST: i64 = -32600;
/// The method does not exist.
pub const METHOD_NOT_FOUND: i64 = -32601;
/// Invalid method parameters.
pub const INVALID_PARAMS: i64 = -32602;
/// Internal JSON-RPC error.
pub const INTERNAL_ERROR: i64 = -32603;
/// The route answered a status of 400 or more.
pub const ROUTE_ERROR: i64 = -32000;
/// The re-check refused the caller; the session ended.
pub const SESSION_ENDED: i64 = -32001;
