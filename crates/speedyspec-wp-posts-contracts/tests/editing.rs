//! The editing ports stay object-safe, the keys match the server's and `EditRefused` compares.

use speedyspec_wp_posts_contracts::{
    EditRefused, POST_EDITING, POST_LOCKS, POST_QUERY, POST_WRITES, POSTS, PostEditing, PostLocks,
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
