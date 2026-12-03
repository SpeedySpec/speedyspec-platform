#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's users contracts. This release holds the roles and capabilities module and the reading half of the
//! users module and the current user; the writes, nonces and sessions arrive in later releases, in the same crate.
//!
//! - [`RolesState`] and [`RoleState`] hold a `WP_Roles` and a `WP_Role` object's properties as PHP holds them.
//! - [`RoleSet`] is the `{$prefix}user_roles` option as typed entries, and [`RoleStore`] is the repository over it.
//! - [`Roles`] reads the role definitions from Rust; [`Capabilities`] maps meta capabilities and checks super admins.
//! - [`UserError`] is a failure the users API cannot hide.
//! - [`CapabilityPosts`], [`CapabilityTerms`], [`Comments`], [`ObjectMeta`], [`FileMods`], [`Constants`], [`Sites`],
//!   [`UserLookup`], [`Translator`] and [`Notices`] are the ports the implementations read through.
//! - [`User`] is the `wp_users` row, with [`Redacted`] secrets; [`UserState`] holds a `WP_User` object's properties;
//!   [`UserRepository`] reads the table; [`Users`] reads users from Rust through the object cache.
//! - [`UserById`], [`UserByField`] and [`UserCacheWarmer`] are pluggable.php's `get_userdata()`, `get_user_by()` and
//!   `cache_users()` as ports PHP may rebind.
//! - [`Formatting`], [`Microtime`] and [`CacheCleaners`] are the ports reading users reaches unported code through;
//!   [`SiteFacts`] is what `get_blogs_of_user()` reads from a site, and [`UserWriteError`] a `WP_Error` value.
//! - [`CurrentUser`] is the current user from Rust; [`CurrentUserSetter`], [`CurrentUserGetter`] and
//!   [`LoggedInCheck`] are pluggable.php's `wp_set_current_user()`, `wp_get_current_user()` and `is_user_logged_in()`
//!   as ports PHP may rebind. [`IDENTITY`] is the key the operation contracts' `Identity` is bound at.

mod capabilities;
#[cfg(feature = "conformance")]
pub mod conformance;
mod error;
mod keys;
mod names;
mod users;

pub use capabilities::{
    BlockContextFacts, Capabilities, CapabilityPosts, CapabilityTerms, Comments, Constants,
    FileMods, Notices, ObjectMeta, PostFacts, PostTypeFacts, ROLES_PROPERTIES, RoleEntry, RoleSet,
    RoleState, RoleStore, Roles, RolesState, Sites, StatusFacts, TermFacts, Translator, UserLookup,
};
pub use error::UserError;
pub use keys::{
    CACHE_CLEANERS, CAPABILITIES, CAPABILITY_POSTS, CAPABILITY_TERMS, COMMENTS, CONSTANTS,
    CURRENT_USER, CURRENT_USER_GETTER, CURRENT_USER_SETTER, FILE_MODS, FORMATTING, IDENTITY,
    LOGGED_IN_CHECK, MICROTIME, NOTICES, OBJECT_META, ROLE_STORE, ROLES, SITES, TRANSLATOR,
    USER_BY_FIELD, USER_BY_ID, USER_CACHE_WARMER, USER_LOOKUP, USER_REPOSITORY, USERS,
};
pub use names::{RoleName, SiteId, UserId};
pub use users::{
    CacheCleaners, CurrentUser, CurrentUserGetter, CurrentUserSetter, Formatting, LoggedInCheck,
    Microtime, Redacted, SiteFacts, USER_COLUMNS, USER_PROPERTIES, User, UserByField, UserById,
    UserCacheWarmer, UserField, UserRepository, UserState, UserWriteError, Users,
};
