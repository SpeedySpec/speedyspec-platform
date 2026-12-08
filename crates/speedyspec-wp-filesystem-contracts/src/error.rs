//! What the filesystem API reports.

/// A `WP_Error` the filesystem API returns: its code and message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsError {
    /// The `WP_Error` code (for example `fs_unavailable`).
    pub code: String,
    /// The `WP_Error` message. It never carries a credential.
    pub message: String,
}
