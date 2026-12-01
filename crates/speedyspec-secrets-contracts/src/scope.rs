//! Where a secret lives: one site, or a whole network.

/// A secret's scope. Site and network secrets are kept apart, as the
/// [proposal](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
/// ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)) keeps them; a network read never falls back to a
/// site secret. A site carries its network id too, so a scope names one place across a whole install.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    /// One site (blog) of a network.
    Site { network: u64, blog: u64 },
    /// A network as a whole.
    Network { network: u64 },
}

impl Scope {
    /// The label bound into associated data and keyring contexts: `site:{network}:{blog}` or `network:{network}`.
    pub fn aad_label(&self) -> String {
        match self {
            Scope::Site { network, blog } => format!("site:{network}:{blog}"),
            Scope::Network { network } => format!("network:{network}"),
        }
    }
}
