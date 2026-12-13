//! The ports are object-safe and the keys are namespaced.

use speedyspec_wp_rewrite_contracts::{
    PageHierarchy, Permalinks, PostLookup, Rewrite, RewriteStateSource, keys,
};

#[allow(dead_code)]
fn contracts_are_object_safe(
    _: &dyn PageHierarchy,
    _: &dyn PostLookup,
    _: &dyn Permalinks,
    _: &dyn Rewrite,
    _: &dyn RewriteStateSource,
) {
}

#[test]
fn keys_are_namespaced() {
    for key in [
        keys::REWRITE,
        keys::PAGE_HIERARCHY,
        keys::POST_LOOKUP,
        keys::PERMALINKS,
    ] {
        assert!(key.starts_with("wp.rewrite."), "{key}");
    }
}
