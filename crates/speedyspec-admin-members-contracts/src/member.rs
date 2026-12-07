//! A member installation: where it is and how the hub reaches it.

use serde::{Deserialize, Serialize};
use speedyspec_secrets_contracts::SecretName;

use crate::{InstallationId, MemberId};

/// Whether the hub may write through a database connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Access {
    /// Reads and writes.
    #[serde(rename = "read-write")]
    ReadWrite,
    /// Reads only.
    #[serde(rename = "read-only")]
    ReadOnly,
}

/// What a connected network says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkFacts {
    /// Whether the network uses subdomains.
    pub subdomain_install: bool,
    /// The network's domain.
    pub domain: String,
    /// The network's path.
    pub path: String,
    /// The network's site id.
    pub site_id: u64,
    /// The main blog id.
    pub blog_id: u64,
}

/// A direct database connection. The password is a [`SecretRef`], never a field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseConnection {
    /// The database host.
    pub host: String,
    /// The database name.
    pub database: String,
    /// The database user.
    pub user: String,
    /// The table prefix.
    pub table_prefix: String,
    /// The connection charset, if set.
    pub charset: Option<String>,
    /// The collation, if set.
    pub collate: Option<String>,
    /// Whether writes are allowed.
    pub access: Access,
}

/// A connection through the member's admin API and a bearer token held as a secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenConnection {
    /// The https origin of the member's admin API.
    pub admin_api: String,
    /// The REST root path, such as `/wp-json/`.
    pub rest_root: String,
}

/// How the hub reaches a member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Connection {
    /// Straight to the database.
    Database(DatabaseConnection),
    /// Through the admin API.
    Token(TokenConnection),
}

/// A registered member installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    /// The hub's id for it.
    pub id: MemberId,
    /// The member's own installation id.
    pub installation: InstallationId,
    /// A display name.
    pub name: String,
    /// Its home URL.
    pub home: String,
    /// Its site URL.
    pub site_url: String,
    /// Network facts when it is a multisite.
    pub network: Option<NetworkFacts>,
    /// How to reach it.
    pub connection: Connection,
    /// The compare-and-swap revision.
    pub revision: u64,
}

/// A member before the registry gives it an id and a revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMember {
    /// The member's own installation id.
    pub installation: InstallationId,
    /// A display name.
    pub name: String,
    /// Its home URL.
    pub home: String,
    /// Its site URL.
    pub site_url: String,
    /// Network facts when it is a multisite.
    pub network: Option<NetworkFacts>,
    /// How to reach it.
    pub connection: Connection,
}

/// The name of a secret a member's connection needs, in the Secrets API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretRef(SecretName);

impl SecretRef {
    fn named(installation: &InstallationId, what: &str) -> Self {
        // `member.<uuid>.<what>` only holds [a-z0-9.-] and is 55 bytes at most, so it is always a valid name.
        let name = SecretName::new(&format!("member.{installation}.{what}"))
            .expect("a member secret name is always a valid secret name");
        Self(name)
    }

    /// `member.<uuid>.db-password`.
    pub fn db_password(installation: &InstallationId) -> Self {
        Self::named(installation, "db-password")
    }

    /// `member.<uuid>.token`.
    pub fn token(installation: &InstallationId) -> Self {
        Self::named(installation, "token")
    }

    /// The secret's name.
    pub fn name(&self) -> &SecretName {
        &self.0
    }
}
