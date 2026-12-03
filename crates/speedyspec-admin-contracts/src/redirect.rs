//! Where a classic admin request is sent instead of being rendered. The algorithms that compute it live in
//! speedyspec-admin; this is the value they answer with.

use speedyspec_operation_contracts::Value;

/// A redirect the router answers with: a page to open in the detached admin (`redirect`) or an address to leave for
/// (`location`). Exactly one is `Some`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedirectTarget {
    pub redirect: Option<String>,
    pub location: Option<String>,
}

impl RedirectTarget {
    /// `{"redirect": …, "location": …}`, `null` for the one that is `None`.
    pub fn to_value(&self) -> Value {
        let text = |t: &Option<String>| t.as_deref().map_or(Value::Null, Value::from);
        Value::map([
            ("redirect", text(&self.redirect)),
            ("location", text(&self.location)),
        ])
    }
}
