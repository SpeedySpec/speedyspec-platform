//! Attachment writes and uploads from the admin: the ports over `wp_delete_attachment()` and `media_handle_upload()`.

/// Why an attachment operation failed.
#[derive(Debug, Clone, PartialEq)]
pub enum AttachmentError {
    /// The database failed.
    Db(String),
    /// A hook callback failed.
    Hook(String),
    /// PHP code threw.
    Thrown(String),
}

/// The attachment writes the media list and the attach flow use.
pub trait AttachmentWrites {
    /// `wp_delete_attachment( $id, $force )`: `false` where it returns `false` or `null`.
    fn delete(&self, attachment_id: u64, force: bool) -> Result<bool, AttachmentError>;

    /// The direct `UPDATE posts SET post_parent = %d WHERE post_type = 'attachment' AND ID IN (...)`: parent `0`
    /// detaches. There is no `wp_update_post()` and no `save_post`. Answers the rows affected, `0` where
    /// `$wpdb->query()` is `false`.
    fn set_parent(&self, ids: &[u64], parent: u64) -> Result<u64, AttachmentError>;

    /// `clean_attachment_cache()`, its action inside.
    fn clean_cache(&self, attachment_id: u64) -> Result<(), AttachmentError>;

    /// The `MEDIA_TRASH` constant.
    fn media_trash(&self) -> bool;

    /// `SELECT ID FROM posts WHERE post_type = 'attachment' AND post_status = 'trash'`
    /// (`wp_admin_attachments_to_empty()`).
    fn trash_ids(&self) -> Result<Vec<u64>, AttachmentError>;
}

/// What an upload came to.
#[derive(Debug, Clone, PartialEq)]
pub enum UploadOutcome {
    /// The new attachment's id.
    Uploaded(u64),
    /// `media_handle_upload()` returned a `WP_Error`.
    Refused {
        /// The error's message.
        message: String,
    },
}

/// The upload flow of `async-upload.php`.
pub trait Uploads {
    /// `wp_admin_upload_media( $field, $post_id )` after `_wp_admin_upload_post_id()`:
    /// `media_handle_upload( $field, $post_id )` over `$_FILES` (`wp_handle_upload()`, `wp_insert_attachment()`,
    /// the alt meta, the `X-WP-Upload-Attachment-ID` header and the sub-sizes).
    fn upload(&self, field: &str, post_id: u64) -> Result<UploadOutcome, AttachmentError>;

    /// `get_attached_file()`.
    fn attached_file(&self, attachment_id: u64) -> Result<Option<String>, AttachmentError>;

    /// `wp_get_attachment_image_src( $id, $size, $icon )[0]`.
    fn image_src(
        &self,
        attachment_id: u64,
        size: &str,
        icon: bool,
    ) -> Result<Option<String>, AttachmentError>;

    /// `wp_get_attachment_url()`.
    fn url(&self, attachment_id: u64) -> Result<Option<String>, AttachmentError>;
}
