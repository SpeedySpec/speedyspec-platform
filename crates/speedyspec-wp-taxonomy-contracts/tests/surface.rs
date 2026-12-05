//! The taxonomy contracts' values: `WP_Taxonomy`'s defaults and property order, PHP's key rule for names, and the
//! `WP_Error` codes and messages of WordPress 7.2-RC2.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_taxonomy_contracts::{
    Attachments, DefaultTerms, Formatting, Notices, PROPERTIES, RequestContext, RestControllers,
    Rewrite, TERM_WRITES, TERMS, Taxonomies, TaxonomyName, TaxonomyState, Term, TermDeleted,
    TermError, TermIds, TermLookup, TermRefusal, TermWriteError, TermWrites, Terms, ThemeSupports,
    Translator,
};

fn s(text: &str) -> PhpValue {
    PhpValue::Str(text.as_bytes().to_vec())
}

fn k(text: &str) -> PhpKey {
    PhpKey::Str(text.as_bytes().to_vec())
}

#[test]
fn default_state_matches_the_class() {
    assert_eq!(PROPERTIES.len(), 29);
    assert_eq!(
        PROPERTIES,
        [
            "name",
            "label",
            "labels",
            "description",
            "public",
            "publicly_queryable",
            "hierarchical",
            "show_ui",
            "show_in_menu",
            "show_in_nav_menus",
            "show_tagcloud",
            "show_in_quick_edit",
            "show_admin_column",
            "meta_box_cb",
            "meta_box_sanitize_cb",
            "object_type",
            "cap",
            "rewrite",
            "query_var",
            "update_count_callback",
            "show_in_rest",
            "rest_base",
            "rest_namespace",
            "rest_controller_class",
            "rest_controller",
            "default_term",
            "sort",
            "args",
            "_builtin",
        ]
    );
    let state = TaxonomyState::default();
    assert_eq!(state.description, s(""));
    for truthy in [
        &state.public,
        &state.publicly_queryable,
        &state.show_ui,
        &state.show_in_menu,
        &state.show_in_nav_menus,
        &state.show_tagcloud,
        &state.show_in_quick_edit,
    ] {
        assert_eq!(*truthy, PhpValue::Bool(true));
    }
    assert_eq!(state.hierarchical, PhpValue::Bool(false));
    assert_eq!(state.show_admin_column, PhpValue::Bool(false));
    for null in [
        &state.name,
        &state.label,
        &state.labels,
        &state.meta_box_cb,
        &state.object_type,
        &state.cap,
        &state.rewrite,
        &state.query_var,
        &state.rest_controller,
        &state.default_term,
        &state.sort,
        &state.args,
        &state.builtin,
    ] {
        assert_eq!(*null, PhpValue::Null);
    }
    assert!(state.dynamic.is_empty());
}

#[test]
fn set_routes_declared_and_dynamic() {
    let mut state = TaxonomyState::default();
    state.set(b"public", PhpValue::Bool(false));
    assert_eq!(state.public, PhpValue::Bool(false));
    state.set(b"_builtin", PhpValue::Bool(true));
    assert_eq!(state.builtin, PhpValue::Bool(true));
    state.set(b"foo", s("a"));
    state.set(b"bar", s("b"));
    state.set(b"foo", s("c"));
    assert_eq!(state.dynamic, vec![(k("foo"), s("c")), (k("bar"), s("b"))]);
    assert_eq!(state.get(b"foo"), Some(&s("c")));
    assert_eq!(state.get(b"public"), Some(&PhpValue::Bool(false)));
    assert_eq!(state.get(b"missing"), None);
}

#[test]
fn properties_order_is_get_object_vars() {
    let mut state = TaxonomyState::default();
    state.set(b"zzz", s("z"));
    state.set(b"name", s("genre"));
    let props = state.properties();
    assert_eq!(props.len(), 30);
    let names: Vec<PhpKey> = props.iter().map(|(key, _)| key.clone()).collect();
    let mut expected: Vec<PhpKey> = PROPERTIES.iter().map(|p| k(p)).collect();
    expected.push(k("zzz"));
    assert_eq!(names, expected);
    assert_eq!(props[0].1, s("genre"));
    let back = TaxonomyState::from_properties(props.clone());
    assert_eq!(back.properties(), props);
    match state.to_php() {
        PhpValue::Object { class, properties } => {
            assert_eq!(class, "WP_Taxonomy");
            assert_eq!(properties, props);
        }
        other => panic!("not an object: {other:?}"),
    }
}

#[test]
fn key_follows_php() {
    assert_eq!(TaxonomyName::new("123").key(), PhpKey::Int(123));
    assert_eq!(TaxonomyName::new("-5").key(), PhpKey::Int(-5));
    for stays in ["0123", "-0", "1e3", "genre"] {
        assert_eq!(TaxonomyName::new(stays).key(), k(stays), "{stays}");
    }
    assert_eq!(TaxonomyName::from("genre").as_bytes(), b"genre");
}

#[test]
fn term_errors_carry_rc2_text() {
    assert_eq!(
        TermError::TaxonomyLengthInvalid.code(),
        "taxonomy_length_invalid"
    );
    assert_eq!(
        TermError::TaxonomyLengthInvalid.message(),
        "Taxonomy names must be between 1 and 32 characters in length."
    );
    assert_eq!(TermError::InvalidTaxonomy.code(), "invalid_taxonomy");
    assert_eq!(TermError::InvalidTaxonomy.message(), "Invalid taxonomy.");
    assert_eq!(TermError::BuiltinTaxonomy.code(), "invalid_taxonomy");
    assert_eq!(
        TermError::BuiltinTaxonomy.message(),
        "Unregistering a built-in taxonomy is not allowed."
    );
}

#[test]
fn traits_are_object_safe() {
    fn _taxonomies(_: &dyn Taxonomies) {}
    fn _translator(_: &dyn Translator) {}
    fn _formatting(_: &dyn Formatting) {}
    fn _notices(_: &dyn Notices) {}
    fn _request(_: &dyn RequestContext) {}
    fn _rewrite(_: &dyn Rewrite) {}
    fn _rest(_: &dyn RestControllers) {}
    fn _theme(_: &dyn ThemeSupports) {}
    fn _defaults(_: &dyn DefaultTerms) {}
    fn _attachments(_: &dyn Attachments) {}
}

#[test]
fn term_ports_are_object_safe() {
    fn _terms(_: &dyn Terms) {}
    fn _writes(_: &dyn TermWrites) {}
}

#[test]
fn term_keys_values() {
    assert_eq!(TERMS, "SpeedySpec\\WpTaxonomy\\Terms");
    assert_eq!(TERM_WRITES, "SpeedySpec\\WpTaxonomy\\TermWrites");
}

#[test]
fn term_values_traits() {
    fn value<T: Clone + std::fmt::Debug + PartialEq>() {}
    fn plain<T: Copy + Eq>() {}
    value::<Term>();
    value::<TermLookup>();
    value::<TermRefusal>();
    value::<TermIds>();
    value::<TermDeleted>();
    plain::<TermIds>();
    plain::<TermDeleted>();
}

#[test]
fn term_write_error_refused_keeps_data() {
    let refusal = TermRefusal {
        code: "term_exists".into(),
        message: "A term with the name provided already exists in this taxonomy.".into(),
        data: PhpValue::Int(7),
    };
    let error = TermWriteError::Refused(refusal.clone());
    match error {
        TermWriteError::Refused(got) => {
            assert_eq!(got, refusal);
            assert_eq!(got.data, PhpValue::Int(7));
        }
        TermWriteError::Failed(_) => panic!("a refusal stays a refusal"),
    }
}
