//! Which way WordPress writes files, and how it connects.

use crate::credentials::{FsConstants, Resolved};
use crate::error::FsError;

/// The directory a filesystem method is asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsContext {
    /// `WP_PLUGIN_DIR`.
    Plugins,
    /// `get_theme_root()`.
    Themes,
    /// Any directory.
    Path(String),
}

/// What `get_filesystem_method()` answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsMethod {
    /// `direct`: PHP writes the files itself.
    Direct,
    /// `ssh2`.
    Ssh2,
    /// `ftpext`.
    FtpExt,
    /// `ftpsockets`.
    FtpSockets,
    /// Any other value, as a plugin's `filesystem_method` filter may return.
    Other(String),
}

/// How the connection form's transports are available (`extension_loaded()` checks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transports {
    /// The `ftp` extension is loaded.
    pub ftp_ext: bool,
    /// `fsockopen()` is usable.
    pub sockets: bool,
    /// The `ssh2` extension is loaded.
    pub ssh2: bool,
}

/// WordPress's filesystem API.
pub trait Filesystem {
    /// `get_filesystem_method( [], $context, $relaxed )`.
    ///
    /// Fires the `filesystem_method` filter.
    fn method(&self, context: &FsContext, relaxed: bool) -> FsMethod;

    /// `WP_Filesystem( $credentials, $context, $relaxed )`, with the credentials that
    /// `request_filesystem_credentials()` resolved to.
    ///
    /// Fires the `filesystem_method_file` and `filesystem_method` filters (through `get_filesystem_method()`).
    /// `Err(Some(_))` is the error `$wp_filesystem->errors` holds; `Err(None)` is a plain `false`.
    fn connect(
        &self,
        resolved: &Resolved,
        context: &FsContext,
        relaxed: bool,
    ) -> Result<(), Option<FsError>>;

    /// The `extension_loaded()` checks `request_filesystem_credentials()` makes to decide which connection types it
    /// offers. Fires no hook.
    fn transports(&self) -> Transports;

    /// The `FTP_HOST`, `FTP_USER`, `FTP_PASS`, `FTP_PUBKEY`, `FTP_PRIKEY`, `FTP_SSL`, `FTP_SSH` and `FS_METHOD`
    /// constants as defined. Fires no hook.
    fn constants(&self) -> FsConstants;
}
