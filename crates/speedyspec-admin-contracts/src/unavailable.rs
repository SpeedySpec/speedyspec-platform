//! "Not converted yet": what a caller sees when a WordPress area the route needs has nothing bound.

use speedyspec_operation_contracts::Value;

use crate::AdminReply;

/// The error code of a write that cannot do its job.
pub const UNAVAILABLE_CODE: &str = "ss_admin_unavailable";

/// The message of a write that cannot do its job.
pub const UNAVAILABLE_MESSAGE: &str = "This part of the admin is not available yet.";

/// A 501 for a write whose whole purpose needs `area`.
pub fn unavailable_reply(area: &str) -> AdminReply {
    AdminReply {
        status: 501,
        body: Value::map([
            ("code", Value::from(UNAVAILABLE_CODE)),
            ("message", Value::from(UNAVAILABLE_MESSAGE)),
            (
                "data",
                Value::map([("status", Value::Int(501)), ("area", Value::from(area))]),
            ),
        ]),
        headers: Vec::new(),
    }
}

/// `body` (a map) with `areas` added to its `unavailable` list, each once. Other values come back unchanged.
pub fn with_unavailable(body: Value, areas: &[&str]) -> Value {
    let Value::Map(mut map) = body else {
        return body;
    };
    let list = map
        .entry("unavailable".to_owned())
        .or_insert_with(|| Value::List(Vec::new()));
    if let Value::List(items) = list {
        for area in areas {
            let area = Value::from(*area);
            if !items.contains(&area) {
                items.push(area);
            }
        }
    }
    Value::Map(map)
}
