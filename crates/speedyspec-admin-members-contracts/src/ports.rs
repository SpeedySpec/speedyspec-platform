//! The ports the members seam binds: Repositories for members, grants and links, the secret store, the signer, and
//! the member-side role application.

use speedyspec_secrets_contracts::Secret;

use crate::{
    AssertionClaims, AssertionRejected, EffectiveRole, Grant, InstallationId, Link, LinkRequest,
    Member, MemberId, MembersError, NewMember, SecretRef,
};

/// The Repository for [`Member`].
pub trait MemberRegistry {
    /// Every member.
    fn list(&self) -> Result<Vec<Member>, MembersError>;
    /// One member.
    fn get(&self, id: MemberId) -> Result<Option<Member>, MembersError>;
    /// Registers a member and allocates its id from the hub's id sequence.
    fn add(&self, member: &NewMember) -> Result<MemberId, MembersError>;
    /// Compare-and-swap on the revision; returns the stored member at revision + 1.
    fn update(&self, member: &Member) -> Result<Member, MembersError>;
    /// Removes a member; whether it existed.
    fn remove(&self, id: MemberId) -> Result<bool, MembersError>;
    /// Whether a raw id (a blog id, a user id) names a member.
    fn is_member(&self, id: u64) -> Result<bool, MembersError>;
}

/// The Repository for [`Grant`].
pub trait MemberGrants {
    /// Every grant a user holds.
    fn for_user(&self, user: u64) -> Result<Vec<Grant>, MembersError>;
    /// Every grant on a member.
    fn for_member(&self, member: MemberId) -> Result<Vec<Grant>, MembersError>;
    /// One grant.
    fn get(&self, user: u64, member: MemberId) -> Result<Option<Grant>, MembersError>;
    /// Stores a grant; returns it at revision + 1.
    fn put(&self, grant: &Grant) -> Result<Grant, MembersError>;
    /// Removes a grant; whether it existed.
    fn remove(&self, user: u64, member: MemberId) -> Result<bool, MembersError>;
}

/// The Repository for [`Link`].
pub trait MemberLinks {
    /// The local user a hub user is linked to on a member.
    fn get(&self, user: u64, member: MemberId) -> Result<Option<i64>, MembersError>;
    /// Stores a link.
    fn put(&self, link: &Link) -> Result<(), MembersError>;
    /// Drops every link on a member.
    fn remove_member(&self, member: MemberId) -> Result<(), MembersError>;
    /// Drops every link a user holds.
    fn remove_user(&self, user: u64) -> Result<(), MembersError>;
}

/// A member's connection secrets, held by the Secrets API. Nothing here returns a plaintext except [`reveal`].
///
/// [`reveal`]: ConnectionSecrets::reveal
pub trait ConnectionSecrets {
    /// Stores a secret, on behalf of the hub user `actor`.
    fn put(&self, secret: &SecretRef, value: &[u8], actor: u64) -> Result<(), MembersError>;
    /// The secret, which zeroizes on drop and never prints.
    fn reveal(&self, secret: &SecretRef) -> Result<Option<Secret>, MembersError>;
    /// Deletes a secret; whether it existed.
    fn delete(&self, secret: &SecretRef, actor: u64) -> Result<bool, MembersError>;
}

/// Signs and verifies identity assertions.
pub trait AssertionSigner {
    /// The compact token for the claims.
    fn sign(&self, claims: &AssertionClaims) -> Result<String, MembersError>;
    /// The claims of a token addressed to `audience` and valid at `now` (Unix seconds).
    fn verify(
        &self,
        token: &str,
        audience: &InstallationId,
        now: i64,
    ) -> Result<AssertionClaims, AssertionRejected>;
}

/// The member side: applies a grant's role to the linked local user.
pub trait MemberRoles {
    /// Finds or creates the local user the request describes and records the link; returns its id.
    fn link_or_create(
        &self,
        request: &LinkRequest,
        hub: &InstallationId,
        hub_user: u64,
    ) -> Result<i64, MembersError>;
    /// The local user already linked to a hub user.
    fn find_link(&self, hub: &InstallationId, hub_user: u64) -> Result<Option<i64>, MembersError>;
    /// Applies the role when `grant_revision` is newer than the last applied.
    fn apply(
        &self,
        local_user: i64,
        role: &EffectiveRole,
        grant_revision: u64,
    ) -> Result<(), MembersError>;
}
