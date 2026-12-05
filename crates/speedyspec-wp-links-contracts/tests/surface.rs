//! The ports are object-safe, the keys are the container names, the plain values are plain, and the crate links
//! no PHP.

use speedyspec_wp_links_contracts::{Bookmark, BookmarkError, BookmarkWrites, Bookmarks, keys};

fn _object_safe_bookmarks(_: &dyn Bookmarks) {}
fn _object_safe_writes(_: &dyn BookmarkWrites) {}

fn _plain<T: Clone + std::fmt::Debug + PartialEq>() {}
fn _plain_values() {
    _plain::<Bookmark>();
    _plain::<BookmarkError>();
}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(keys::BOOKMARKS, "SpeedySpec\\WpLinks\\Bookmarks");
    assert_eq!(keys::BOOKMARK_WRITES, "SpeedySpec\\WpLinks\\BookmarkWrites");
}

#[test]
fn the_error_displays_and_compares() {
    let error = BookmarkError::Database("gone".to_owned());
    assert_eq!(error.clone(), error);
    assert!(error.to_string().contains("gone"));
    assert_ne!(error, BookmarkError::Hook("gone".to_owned()));
    let _: &dyn std::error::Error = &error;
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
