#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's users contracts: the roles and capabilities module, and the users, authentication and nonces modules
//! the admin shell reads through.
//!
//! - [`RolesState`] and [`RoleState`] hold a `WP_Roles` and a `WP_Role` object's properties as PHP holds them.
//! - [`RoleSet`] is the `{$prefix}user_roles` option as typed entries, and [`RoleStore`] is the repository over it.
//! - [`Roles`] reads the role definitions from Rust; [`Capabilities`] maps meta capabilities and checks super admins.
//! - [`UserError`] is a failure the users API cannot hide.
//! - [`CapabilityPosts`], [`CapabilityTerms`], [`Comments`], [`ObjectMeta`], [`FileMods`], [`Constants`], [`Sites`],
//!   [`UserLookup`], [`Translator`] and [`Notices`] are the ports the implementations read through.
//! - [`Users`] reads a user's display name, locale, avatar and settings.
//! - [`Authentication`] signs in ([`Credentials`] to [`SignedIn`] or [`AuthFailure`]) and out, and keeps WordPress's
//!   sessions ([`WpSession`]); [`SessionTokens`] issues and verifies the admin shell's JWT session tokens
//!   ([`SessionClaims`], [`SessionMethod`], [`TokenIssueError`], [`TokenRejected`]); [`SessionChanges`] answers which
//!   users' sessions changed ([`ChangeSet`]).
//! - [`Nonces`] creates and verifies WordPress's nonces.

mod auth;
mod capabilities;
#[cfg(feature = "conformance")]
pub mod conformance;
mod error;
mod keys;
mod names;
mod nonces;
mod users;

pub use auth::{
    AuthFailure, Authentication, ChangeSet, Credentials, SessionChanges, SessionClaims,
    SessionMethod, SessionTokens, SignedIn, TokenIssueError, TokenRejected, WpSession,
};
pub use capabilities::{
    BlockContextFacts, Capabilities, CapabilityPosts, CapabilityTerms, Comments, Constants,
    FileMods, Notices, ObjectMeta, PostFacts, PostTypeFacts, ROLES_PROPERTIES, RoleEntry, RoleSet,
    RoleState, RoleStore, Roles, RolesState, Sites, StatusFacts, TermFacts, Translator, UserLookup,
};
pub use error::UserError;
pub use keys::{
    AUTHENTICATION, CAPABILITIES, CAPABILITY_POSTS, CAPABILITY_TERMS, COMMENTS, CONSTANTS,
    FILE_MODS, NONCES, NOTICES, OBJECT_META, ROLE_STORE, ROLES, SESSION_CHANGES, SESSION_TOKENS,
    SITES, TRANSLATOR, USER_LOOKUP, USERS,
};
pub use names::{RoleName, SiteId, UserId};
pub use nonces::Nonces;
pub use users::Users;
