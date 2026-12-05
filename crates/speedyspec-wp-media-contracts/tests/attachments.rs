//! The attachment ports are object-safe, their keys are the container's names and their values compare.

use speedyspec_wp_media_contracts::{
    ATTACHMENT_WRITES, AttachmentError, AttachmentWrites, UPLOADS, UploadOutcome, Uploads,
};

fn _writes_object_safe(_: &dyn AttachmentWrites) {}
fn _uploads_object_safe(_: &dyn Uploads) {}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(ATTACHMENT_WRITES, "SpeedySpec\\WpMedia\\AttachmentWrites");
    assert_eq!(UPLOADS, "SpeedySpec\\WpMedia\\Uploads");
}

#[test]
fn upload_outcome_is_clone_debug_and_eq() {
    let refused = UploadOutcome::Refused {
        message: "no".into(),
    };
    assert_eq!(refused.clone(), refused);
    assert_ne!(refused, UploadOutcome::Uploaded(3));
    assert!(format!("{refused:?}").contains("Refused"));
}

#[test]
fn attachment_error_is_clone_debug_and_eq() {
    let error = AttachmentError::Db("x".into());
    assert_eq!(error.clone(), error);
    assert_ne!(error, AttachmentError::Hook("x".into()));
    assert_ne!(error, AttachmentError::Thrown("x".into()));
    assert!(format!("{error:?}").contains("Db"));
}
