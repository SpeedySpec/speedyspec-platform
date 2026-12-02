//! What the admin contracts' operations can fail with.

use std::fmt;

/// An admin registration or route failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdminError {
    /// Not a valid admin page path (`options-general.php`, `admin.php?page=acme`).
    InvalidPath(String),
    /// Not a component contract id (`<namespace>/<name>`).
    InvalidContractId(String),
    /// An empty component id.
    InvalidComponentId(String),
    /// Not an admin route name (`ss-admin-api/<name>`).
    InvalidRouteName(String),
    /// Not an allowed admin origin (`scheme://host[:port]` or `scheme://*.rest`).
    InvalidOrigin(String),
    /// A route pattern that does not compile.
    InvalidRoute(String),
    /// The WordPress area a route needs is not converted yet: nothing is bound for it.
    Unavailable { area: String },
    /// A handler's error, served as WordPress's `{code, message, data: {status}}`.
    Handler {
        code: String,
        message: String,
        status: u16,
    },
}

impl fmt::Display for AdminError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdminError::InvalidPath(p) => write!(f, "not an admin page path: {p:?}"),
            AdminError::InvalidContractId(id) => write!(f, "not a component contract id: {id:?}"),
            AdminError::InvalidComponentId(id) => write!(f, "not a component id: {id:?}"),
            AdminError::InvalidRouteName(name) => write!(f, "not an admin route name: {name:?}"),
            AdminError::InvalidOrigin(origin) => write!(f, "not an admin origin: {origin:?}"),
            AdminError::InvalidRoute(why) => write!(f, "invalid admin route: {why}"),
            AdminError::Unavailable { area } => write!(f, "the {area} area is not available yet"),
            AdminError::Handler {
                code,
                message,
                status,
            } => write!(f, "{code} ({status}): {message}"),
        }
    }
}

impl std::error::Error for AdminError {}
