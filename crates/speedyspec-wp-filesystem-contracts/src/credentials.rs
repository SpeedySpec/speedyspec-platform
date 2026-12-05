//! The connection details `request_filesystem_credentials()` works with, and the secrets inside them.

use std::fmt;

/// A secret string (a password, a key, a cookie value). `Debug` prints `[redacted]`; it has no `Serialize`.
///
/// This is not `speedyspec_secrets_contracts::Secret`: it only redacts `Debug` and does not zeroize.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    /// Wraps a secret.
    pub fn new(value: String) -> Self {
        Secret(value)
    }

    /// The secret itself. Call it only where the secret is used, never to log or answer.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// The connection type of the credentials form (`connection_type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionType {
    /// `ftp`.
    Ftp,
    /// `ftps`.
    Ftps,
    /// `ssh`.
    Ssh,
}

/// The filesystem credentials a request supplied or the constants defined.
///
/// `Clone` is derived so an upgrader skin can hand the credentials on; `Debug` prints the secrets redacted.
#[derive(Clone)]
pub struct FsCredentials {
    /// `hostname`.
    pub hostname: String,
    /// The port, if given.
    pub port: Option<u16>,
    /// `username`.
    pub username: String,
    /// `password`.
    pub password: Secret,
    /// `public_key`.
    pub public_key: Secret,
    /// `private_key`.
    pub private_key: Secret,
    /// `connection_type`.
    pub connection_type: ConnectionType,
}

impl fmt::Debug for FsCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FsCredentials")
            .field("hostname", &self.hostname)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &self.password)
            .field("public_key", &self.public_key)
            .field("private_key", &self.private_key)
            .field("connection_type", &self.connection_type)
            .finish()
    }
}

/// What `request_filesystem_credentials()` resolved to.
#[derive(Debug, Clone)]
pub enum Resolved {
    /// The `direct` method: no credentials are needed.
    Direct,
    /// Credentials to connect with.
    Credentials(FsCredentials),
}

/// The `FTP_*` and `FS_METHOD` constants, when defined.
#[derive(Clone, Default)]
pub struct FsConstants {
    /// `FTP_HOST`.
    pub ftp_host: Option<String>,
    /// `FTP_USER`.
    pub ftp_user: Option<String>,
    /// `FTP_PASS`.
    pub ftp_pass: Option<Secret>,
    /// `FTP_PUBKEY`.
    pub ftp_pubkey: Option<Secret>,
    /// `FTP_PRIKEY`.
    pub ftp_prikey: Option<Secret>,
    /// `FTP_SSL`.
    pub ftp_ssl: bool,
    /// `FTP_SSH`.
    pub ftp_ssh: bool,
    /// `FS_METHOD`.
    pub fs_method: Option<String>,
}

impl fmt::Debug for FsConstants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FsConstants")
            .field("ftp_host", &self.ftp_host)
            .field("ftp_user", &self.ftp_user)
            .field("ftp_pass", &self.ftp_pass)
            .field("ftp_pubkey", &self.ftp_pubkey)
            .field("ftp_prikey", &self.ftp_prikey)
            .field("ftp_ssl", &self.ftp_ssl)
            .field("ftp_ssh", &self.ftp_ssh)
            .field("fs_method", &self.fs_method)
            .finish()
    }
}
