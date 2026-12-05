//! `WP_Community_Events`. HTTP and the `community-events-*` site transients live in the implementation.

use speedyspec_operation_contracts::Value;

use crate::EventsError;

/// The community events the Events and News widget shows.
pub trait CommunityEvents {
    /// `WP_Community_Events::get_unsafe_client_ip()` over the request's `$_SERVER`.
    fn client_ip(&self) -> Option<String>;
    /// `WP_Community_Events::get_cached_events()`; `None` for `false`.
    fn cached_events(&self, user_id: u64, location: &Value) -> Option<Value>;
    /// `WP_Community_Events::get_events()`: the events response, or the `WP_Error` it returned.
    fn events(
        &self,
        user_id: u64,
        location: &Value,
        search: &str,
        timezone: &str,
    ) -> Result<Value, EventsError>;
}
