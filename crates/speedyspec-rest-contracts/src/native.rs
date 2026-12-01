//! Native routes: routes answered by Rust that are not operations (the admin API's plain routes).

use speedyspec_operation_contracts::Caller;

use crate::{RestResponse, SharedRequest};

/// The REST transport's name, as bindings and callers name it.
pub const REST: &str = "rest";

/// Routes outside the operation route table. The server asks them after authentication and `rest_pre_dispatch`,
/// before operation routing; their response then passes `rest_post_dispatch`, `_fields` and
/// `rest_pre_serve_request` like any other.
pub trait NativeRoutes {
    /// Answers `request` when one of these routes matches it; `None` passes it on to operation routing.
    fn answer(&self, request: &SharedRequest, caller: &Caller) -> Option<RestResponse>;
}
