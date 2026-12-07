//! The requests being dispatched (WordPress's `WP_REST_Server::$dispatching_requests`), as a port.

use crate::{RestResponse, SharedRequest};

/// The REST requests the server is dispatching, innermost last. An operation's handler sees only its input; through
/// this port a handler that needs the whole request reads it, and answers it with a full response (status, headers
/// and links) in place of its output. The REST server implements it; anything else takes it as a dependency.
pub trait DispatchingRequests {
    /// The innermost request being dispatched; `None` outside a dispatch.
    fn current(&self) -> Option<SharedRequest>;

    /// Answers the innermost request being dispatched with `response`. Outside a dispatch it does nothing.
    fn answer(&self, response: RestResponse);
}
