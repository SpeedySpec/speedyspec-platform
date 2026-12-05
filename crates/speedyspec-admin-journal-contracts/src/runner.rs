//! The port that replays an entry's route call.

use speedyspec_admin_contracts::{AdminCall, AdminError, AdminReply};

/// Runs a registered admin route as the call's user.
pub trait RouteRunner {
    /// Runs the registered route `call.route` with `call.method` as `call.user`, the capability checked now.
    ///
    /// Fails with [`AdminError::Unavailable`] (`area: "route"`) for an unknown route name, and with
    /// [`AdminError::InvalidRoute`] for a method the route lacks or path params its pattern refuses.
    fn run(&self, call: &AdminCall) -> Result<AdminReply, AdminError>;
}
