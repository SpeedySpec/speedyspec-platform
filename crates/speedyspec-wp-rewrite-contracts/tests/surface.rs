//! The ports are object-safe and the keys are namespaced.

use speedyspec_wp_rewrite_contracts::{
    PageHierarchy, Permalinks, PostLookup, Rewrite, RewriteStateSource, RuleMatcher, UrlParsing,
    keys,
};

#[allow(dead_code)]
fn contracts_are_object_safe(
    _: &dyn PageHierarchy,
    _: &dyn PostLookup,
    _: &dyn Permalinks,
    _: &dyn Rewrite,
    _: &dyn RewriteStateSource,
    _: &dyn RuleMatcher,
    _: &dyn UrlParsing,
) {
}

/// The sibling contracts crates' convention: `SpeedySpec\<Seam>\<Port>`, the port named as its trait is.
#[test]
fn keys_are_namespaced() {
    let port = keys::REWRITE.strip_prefix("SpeedySpec\\WpRewrite\\");
    assert_eq!(port, Some("Rewrite"), "{}", keys::REWRITE);
}
