//! The private `upgrader` attachments between an upload and an install.

use std::path::PathBuf;

/// A file PHP parsed from the multipart request (`$_FILES[...]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedFile {
    /// `name`: the client's file name.
    pub name: String,
    /// `tmp_name`: where PHP put it.
    pub tmp_path: PathBuf,
    /// `size`, in bytes.
    pub size: u64,
    /// `error`: the `UPLOAD_ERR_*` code.
    pub error: i32,
}

/// An attachment holding an uploaded package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPackage {
    /// The attachment ID.
    pub id: u64,
    /// `get_attached_file()`: the package on disk.
    pub path: PathBuf,
    /// The attachment's `post_title`: the client's file name.
    pub filename: String,
    /// `post_author`.
    pub owner: u64,
    /// Whether `post_status` is `private`.
    pub private: bool,
    /// Whether `_wp_attachment_context` is `upgrader`.
    pub upgrader_context: bool,
}

/// A failure storing a package, as a `WP_Error` code and message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageError {
    /// `upload_error`, `incompatible_archive` or another `WP_Error` code.
    pub code: String,
    /// The message, in WordPress's English.
    pub message: String,
}

/// The `upgrader` attachments (`_wp_admin_store_package_file()` and `_wp_admin_package_file()`).
pub trait UploadedPackages {
    /// `_wp_admin_store_package_file()`: `wp_handle_upload()` with `test_form` and `test_type` off, then
    /// `wp_zip_file_is_valid()` and `wp_insert_attachment()` (context `upgrader`, status `private`), then
    /// `wp_schedule_single_event()` two hours ahead for `upgrader_scheduled_cleanup`.
    ///
    /// `wp_handle_upload()` fires `wp_handle_upload_prefilter`, `wp_handle_upload_overrides`,
    /// `pre_move_uploaded_file` and `wp_handle_upload`; `wp_zip_file_is_valid()` fires `unzip_file_use_ziparchive`;
    /// an invalid archive is removed with `wp_delete_file()`.
    fn store(&self, file: &UploadedFile, owner: u64) -> Result<StoredPackage, PackageError>;

    /// `_wp_admin_package_file()`: `get_post()`, `_wp_attachment_context` and `get_attached_file()`.
    fn find(&self, id: u64) -> Option<StoredPackage>;

    /// `wp_delete_attachment( $file['id'] )`: the cleanup `wp_admin_install_uploaded_plugin()` and
    /// `wp_admin_install_uploaded_theme()` run on the stored package.
    fn delete(&self, id: u64) -> bool;
}
