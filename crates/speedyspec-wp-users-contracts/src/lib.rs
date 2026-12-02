#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's users contracts. This release holds the roles and capabilities module; the users, nonces and
//! sessions modules arrive in later minor releases, in the same crate.
//!
//! - [`RolesState`] and [`RoleState`] hold a `WP_Roles` and a `WP_Role` object's properties as PHP holds them.
//! - [`RoleSet`] is the `{$prefix}user_roles` option as typed entries, and [`RoleStore`] is the repository over it.
//! - [`Roles`] reads the role definitions from Rust; [`Capabilities`] maps meta capabilities and checks super admins.
//! - [`UserError`] is a failure the users API cannot hide.
//! - [`CapabilityPosts`], [`CapabilityTerms`], [`Comments`], [`ObjectMeta`], [`FileMods`], [`Constants`], [`Sites`],
//!   [`UserLookup`], [`Translator`] and [`Notices`] are the ports the implementations read through.

mod capabilities;
#[cfg(feature = "conformance")]
pub mod conformance;
mod error;
mod keys;
mod names;

pub use capabilities::{
    BlockContextFacts, Capabilities, CapabilityPosts, CapabilityTerms, Comments, Constants,
    FileMods, Notices, ObjectMeta, PostFacts, PostTypeFacts, ROLES_PROPERTIES, RoleEntry, RoleSet,
    RoleState, RoleStore, Roles, RolesState, Sites, StatusFacts, TermFacts, Translator, UserLookup,
};
pub use error::UserError;
pub use keys::{
    CAPABILITIES, CAPABILITY_POSTS, CAPABILITY_TERMS, COMMENTS, CONSTANTS, FILE_MODS, NOTICES,
    OBJECT_META, ROLE_STORE, ROLES, SITES, TRANSLATOR, USER_LOOKUP,
};
pub use names::{RoleName, SiteId, UserId};
