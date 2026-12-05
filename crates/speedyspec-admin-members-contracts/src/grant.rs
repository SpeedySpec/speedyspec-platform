//! What a hub user may do on a member, and who they are there.

use serde::{Deserialize, Serialize};

use crate::MemberId;

/// A hub user's access to a member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    /// The hub user.
    pub user: u64,
    /// The member.
    pub member: MemberId,
    /// The role slug on the member; `None` means administrator.
    pub role: Option<String>,
    /// An existing local user's login to link to explicitly.
    pub local_login: Option<String>,
    /// Whether the access is read-only.
    pub read_only: bool,
    /// The compare-and-swap revision.
    pub revision: u64,
}

/// The local user a hub user became on a member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// The hub user.
    pub user: u64,
    /// The member.
    pub member: MemberId,
    /// The member's local user id.
    pub local_user: i64,
}
