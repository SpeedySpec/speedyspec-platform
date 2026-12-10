//! The editing ports stay object-safe, the keys match the server's and `EditRefused` compares.

use speedyspec_wp_posts_contracts::{
    BulkEditDone, EditRefused, POST_EDITING, POST_LOCKS, POST_QUERY, POST_WRITES, POSTS,
    PostEditing, PostLocks,
};

fn _locks_object_safe(_: &dyn PostLocks) {}
fn _editing_object_safe(_: &dyn PostEditing) {}

#[test]
fn keys_have_the_published_values() {
    assert_eq!(POSTS, "SpeedySpec\\WpPosts\\Posts");
    assert_eq!(POST_WRITES, "SpeedySpec\\WpPosts\\PostWrites");
    assert_eq!(POST_QUERY, "SpeedySpec\\WpPosts\\PostQuery");
    assert_eq!(POST_EDITING, "SpeedySpec\\WpPosts\\PostEditing");
    assert_eq!(POST_LOCKS, "SpeedySpec\\WpPosts\\PostLocks");
}

#[test]
fn edit_refused_is_clone_debug_and_eq() {
    let died = EditRefused::Died {
        message: "no".into(),
        status: 403,
    };
    assert_eq!(died.clone(), died);
    let error = EditRefused::Error {
        code: "c".into(),
        message: "m".into(),
        status: None,
    };
    assert_ne!(died, error);
    assert!(format!("{error:?}").contains("Error"));
}

#[test]
fn bulk_edit_done_is_clone_debug_eq_and_default() {
    let done = BulkEditDone {
        updated: vec![1],
        skipped: vec![2],
        locked: vec![3],
    };
    assert_eq!(done.clone(), done);
    assert_ne!(done, BulkEditDone::default());
    assert!(BulkEditDone::default().updated.is_empty());
    assert!(format!("{done:?}").contains("locked"));
}

#[allow(dead_code)]
fn _the_added_methods_exist(e: &dyn PostEditing) {
    let _ = e.bulk_edit_posts(speedyspec_php_serialize::PhpValue::Null);
    let _: Result<String, _> = e.unique_post_slug("s", 1, "publish", "post", 0);
    let _: Result<(), _> = e.previous_status_on_untrash(true);
    let _: Result<Vec<u64>, _> = e.ids_to_empty("post", "trash");
    let _: Result<Vec<u64>, _> = e.object_term_ids(1, "category");
    let _: Result<Option<String>, _> = e.terms_to_edit(1, "post_tag");
}
