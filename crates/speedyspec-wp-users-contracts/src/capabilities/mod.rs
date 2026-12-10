//! Roles and capabilities: `WP_Roles`, `WP_Role`, the role definitions' store, `map_meta_cap()` and the super admins
//! (capabilities.php, class-wp-roles.php and class-wp-role.php, WordPress 7.2-RC2).

mod ports;
pub(crate) mod roles;
mod store;
mod surface;

pub use ports::{
    BlockContextFacts, CapabilityPosts, CapabilityTerms, Comments, Constants, FileMods, Network,
    Notices, ObjectMeta, PostFacts, PostTypeFacts, Sites, StatusFacts, TermFacts, Translator,
    UserLookup,
};
pub use roles::{ROLES_PROPERTIES, RoleEntry, RoleSet, RoleState, RolesState};
pub use store::RoleStore;
pub use surface::{Capabilities, Roles};
