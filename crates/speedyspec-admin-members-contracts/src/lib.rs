#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The contracts of connected installations: a hub keeps a registry of member installations, grants its users a
//! role on each, links a hub user to a local user on the member, keeps each member's connection secret in the
//! Secrets API, and signs a short-lived identity assertion the member verifies (the Token pattern).
//!
//! Everything here is plain data and ports. Hub user ids are `u64` (as `AdminCall.user`) and a member's local user
//! ids are `i64`; this crate depends on neither the admin nor the users contracts. No type here holds a password:
//! connection secrets live behind [`ConnectionSecrets`] and are named by a [`SecretRef`].

mod assertion;
mod error;
mod grant;
mod ids;
mod keys;
mod member;
mod ports;

pub use assertion::{
    AssertedAccess, AssertionClaims, AssertionRejected, EffectiveRole, LinkRequest,
};
pub use error::MembersError;
pub use grant::{Grant, Link};
pub use ids::{InstallationId, MemberId};
pub use keys::{
    ASSERTION_SIGNER, CONNECTION_SECRETS, MEMBER_GRANTS, MEMBER_LINKS, MEMBER_REGISTRY,
    MEMBER_ROLES,
};
pub use member::{
    Access, Connection, DatabaseConnection, Member, NetworkFacts, NewMember, SecretRef,
    TokenConnection,
};
pub use ports::{
    AssertionSigner, ConnectionSecrets, MemberGrants, MemberLinks, MemberRegistry, MemberRoles,
};
