//! Validated identifiers: admin page paths, component contract ids and admin route names.

use std::fmt;

use crate::AdminError;

fn slug(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

macro_rules! id {
    ($(#[$doc:meta])* $name:ident, $valid:expr, $error:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// `value`, when it is valid.
            pub fn new(value: &str) -> Result<Self, AdminError> {
                let valid: fn(&str) -> bool = $valid;
                if valid(value) { Ok($name(value.to_owned())) } else { Err(AdminError::$error(value.to_owned())) }
            }

            /// The identifier as text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

id!(
    /// An admin page path, as WordPress names screens: `options-general.php`, `edit.php?post_type=page`,
    /// `admin.php?page=acme`. Anything WordPress's `register_admin_page()` accepts: a non-empty string, kept as given.
    AdminPath,
    |p| !p.is_empty(),
    InvalidPath
);

id!(
    /// A component contract id, `<namespace>/<name>`: `core/settings-general`, `acme/dashboard`.
    ContractId,
    |id| matches!(id.split_once('/'), Some((ns, name)) if slug(ns) && slug(name)),
    InvalidContractId
);

id!(
    /// A page's component id, or the id a plugin's replacement names: any non-empty string, as the reference accepts
    /// (`core/settings-general`, `acme/dashboard`, or anything a plugin registers). Only `parts` are held to
    /// [`ContractId`].
    ComponentId,
    |id| !id.is_empty(),
    InvalidComponentId
);

id!(
    /// An admin route name, `ss-admin-api/<name>`: `ss-admin-api/router`, `ss-admin-api/settings-update`.
    RouteName,
    |name| name.strip_prefix("ss-admin-api/").is_some_and(slug),
    InvalidRouteName
);
