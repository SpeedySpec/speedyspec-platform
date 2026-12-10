//! The ports are object-safe, the keys are the container names, the plain values are plain, and the crate links
//! no PHP.

use speedyspec_wp_comments_contracts::{
    Comment, CommentCounts, CommentError, CommentStatus, CommentTemplates, CommentWriteError,
    CommentWrites, Comments, keys,
};

fn _object_safe_comments(_: &dyn Comments) {}
fn _object_safe_writes(_: &dyn CommentWrites) {}
fn _object_safe_templates(_: &dyn CommentTemplates) {}

fn _plain<T: Clone + std::fmt::Debug + PartialEq>() {}
fn _plain_values() {
    _plain::<Comment>();
    _plain::<CommentCounts>();
    _plain::<CommentError>();
    _plain::<CommentWriteError>();
}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(keys::COMMENTS, "SpeedySpec\\WpComments\\Comments");
    assert_eq!(
        keys::COMMENT_WRITES,
        "SpeedySpec\\WpComments\\CommentWrites"
    );
    assert_eq!(
        keys::COMMENT_TEMPLATES,
        "SpeedySpec\\WpComments\\CommentTemplates"
    );
}

#[test]
fn a_status_names_itself_as_wordpress_does() {
    assert_eq!(CommentStatus::Approved.as_str(), "approved");
    assert_eq!(CommentStatus::Unapproved.as_str(), "unapproved");
    assert_eq!(CommentStatus::Spam.as_str(), "spam");
    assert_eq!(CommentStatus::Trash.as_str(), "trash");
}

#[test]
fn the_errors_display_and_compare() {
    let refused = CommentWriteError::Refused {
        code: "comment_duplicate".to_owned(),
        message: "Duplicate comment detected.".to_owned(),
        status: None,
        data: speedyspec_php_serialize::PhpValue::Int(409),
    };
    assert_eq!(refused.clone(), refused);
    assert!(refused.to_string().contains("comment_duplicate"));
    let failed = CommentWriteError::Failed(CommentError::Database("gone".to_owned()));
    assert!(failed.to_string().contains("gone"));
    assert_ne!(refused, failed);
    let _: &dyn std::error::Error = &failed;
}

#[test]
fn the_crate_links_no_php() {
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = std::fs::read_to_string(manifest).unwrap();
    let deps = text.split("[dependencies]").nth(1).unwrap();
    assert!(!deps.contains("ext-php-rs"));
    assert!(
        !deps
            .lines()
            .any(|l| l.starts_with("speedyspec-php") && !l.starts_with("speedyspec-php-serialize"))
    );
}
