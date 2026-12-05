//! The signed identity assertion a hub sends a member (the Token pattern).

use std::fmt;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{InstallationId, MemberId};

/// The role the assertion asks the member to apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectiveRole {
    /// A network super admin.
    SuperAdmin,
    /// A role by slug. The slug `super-admin` is reserved: it deserializes as [`EffectiveRole::SuperAdmin`].
    Role(String),
}

impl Serialize for EffectiveRole {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SuperAdmin => s.serialize_str("super-admin"),
            Self::Role(slug) => s.serialize_str(slug),
        }
    }
}

impl<'de> Deserialize<'de> for EffectiveRole {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        if s.is_empty() {
            return Err(D::Error::custom("an empty role"));
        }
        Ok(if s == "super-admin" {
            Self::SuperAdmin
        } else {
            Self::Role(s)
        })
    }
}

/// Whether the asserted session may write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssertedAccess {
    /// Reads and writes.
    #[serde(rename = "rw")]
    ReadWrite,
    /// Reads only.
    #[serde(rename = "ro")]
    ReadOnly,
}

/// What the member needs to create or find the local user on the first sign-in.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkRequest {
    /// The login to create.
    pub login: String,
    /// The email address.
    pub email: String,
    /// The display name.
    pub display_name: String,
    /// The login of an existing local user to link instead.
    pub existing: Option<String>,
}

impl fmt::Debug for LinkRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinkRequest")
            .field("login", &self.login)
            .finish_non_exhaustive()
    }
}

/// The claims of the assertion; the field names after `serde` are the JWS payload's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssertionClaims {
    /// The hub's installation id.
    #[serde(rename = "iss")]
    pub hub: InstallationId,
    /// The member the assertion is for.
    #[serde(rename = "aud")]
    pub audience: InstallationId,
    /// The hub user.
    #[serde(rename = "sub")]
    pub hub_user: u64,
    /// The member's id on the hub.
    #[serde(rename = "mem")]
    pub member: MemberId,
    /// The blog inside a connected network, if addressed.
    #[serde(rename = "blg", default, skip_serializing_if = "Option::is_none")]
    pub blog: Option<u64>,
    /// The linked local user, `None` until linked.
    #[serde(rename = "lu", default, skip_serializing_if = "Option::is_none")]
    pub local_user: Option<i64>,
    /// How to link, present only when `local_user` is `None`.
    #[serde(rename = "lnk", default, skip_serializing_if = "Option::is_none")]
    pub link: Option<LinkRequest>,
    /// The role to apply.
    #[serde(rename = "rol")]
    pub role: EffectiveRole,
    /// Whether writes are allowed.
    #[serde(rename = "acc")]
    pub access: AssertedAccess,
    /// The grant's revision.
    #[serde(rename = "grv")]
    pub grant_revision: u64,
    /// The admin base the hub accepted for this request.
    #[serde(rename = "abs", default, skip_serializing_if = "Option::is_none")]
    pub admin_base: Option<String>,
    /// Issued at, Unix seconds.
    #[serde(rename = "iat")]
    pub issued: i64,
    /// Expires at, Unix seconds.
    #[serde(rename = "exp")]
    pub expires: i64,
    /// A unique token id.
    #[serde(rename = "jti")]
    pub id: String,
}

/// Why a member refused an assertion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssertionRejected {
    /// Not a well-formed token or payload.
    Malformed,
    /// An algorithm other than the one expected.
    Algorithm,
    /// The signature does not verify.
    Signature,
    /// Addressed to another installation.
    Audience,
    /// Past its expiry.
    Expired,
    /// Issued in the future.
    NotYetValid,
}

impl fmt::Display for AssertionRejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Malformed => "malformed assertion",
            Self::Algorithm => "unexpected algorithm",
            Self::Signature => "bad signature",
            Self::Audience => "wrong audience",
            Self::Expired => "expired",
            Self::NotYetValid => "not yet valid",
        })
    }
}

impl std::error::Error for AssertionRejected {}
