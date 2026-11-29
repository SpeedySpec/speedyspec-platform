//! `WP_Taxonomy`'s properties as a plain state (class-wp-taxonomy.php, WordPress 7.2-RC2).

use speedyspec_php_serialize::{PhpKey, PhpValue};

use crate::TaxonomyName;

/// `WP_Taxonomy`'s public properties, in the order the class declares them (class-wp-taxonomy.php L23-L281).
/// `get_object_vars()` gives them in this order, then the dynamic ones.
pub const PROPERTIES: [&str; 29] = [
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
];

/// A `WP_Taxonomy` object's properties, each as PHP holds it.
///
/// A plugin may assign anything to any property and WordPress keeps it, so every field is a [`PhpValue`].
/// `set_props()` assigns every argument it is given, known or not (class-wp-taxonomy.php L481-L483), so the arguments
/// that are not declared properties are kept in [`dynamic`](Self::dynamic), in the order they were assigned.
///
/// [`Default`] is the class's declared defaults; a property declared without one is `null`. A plain value: it
/// knows nothing about where it is stored.
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub struct TaxonomyState {
    pub name: PhpValue,
    pub label: PhpValue,
    pub labels: PhpValue,
    pub description: PhpValue,
    pub public: PhpValue,
    pub publicly_queryable: PhpValue,
    pub hierarchical: PhpValue,
    pub show_ui: PhpValue,
    pub show_in_menu: PhpValue,
    pub show_in_nav_menus: PhpValue,
    pub show_tagcloud: PhpValue,
    pub show_in_quick_edit: PhpValue,
    pub show_admin_column: PhpValue,
    pub meta_box_cb: PhpValue,
    pub meta_box_sanitize_cb: PhpValue,
    pub object_type: PhpValue,
    pub cap: PhpValue,
    pub rewrite: PhpValue,
    pub query_var: PhpValue,
    pub update_count_callback: PhpValue,
    pub show_in_rest: PhpValue,
    pub rest_base: PhpValue,
    pub rest_namespace: PhpValue,
    pub rest_controller_class: PhpValue,
    pub rest_controller: PhpValue,
    pub default_term: PhpValue,
    pub sort: PhpValue,
    pub args: PhpValue,
    /// `_builtin`.
    pub builtin: PhpValue,
    /// The properties the class does not declare, in assignment order.
    pub dynamic: Vec<(PhpKey, PhpValue)>,
}

impl Default for TaxonomyState {
    fn default() -> Self {
        let yes = || PhpValue::Bool(true);
        let no = || PhpValue::Bool(false);
        Self {
            name: PhpValue::Null,
            label: PhpValue::Null,
            labels: PhpValue::Null,
            description: PhpValue::Str(Vec::new()),
            public: yes(),
            publicly_queryable: yes(),
            hierarchical: no(),
            show_ui: yes(),
            show_in_menu: yes(),
            show_in_nav_menus: yes(),
            show_tagcloud: yes(),
            show_in_quick_edit: yes(),
            show_admin_column: no(),
            meta_box_cb: PhpValue::Null,
            meta_box_sanitize_cb: PhpValue::Null,
            object_type: PhpValue::Null,
            cap: PhpValue::Null,
            rewrite: PhpValue::Null,
            query_var: PhpValue::Null,
            update_count_callback: PhpValue::Null,
            show_in_rest: PhpValue::Null,
            rest_base: PhpValue::Null,
            rest_namespace: PhpValue::Null,
            rest_controller_class: PhpValue::Null,
            rest_controller: PhpValue::Null,
            default_term: PhpValue::Null,
            sort: PhpValue::Null,
            args: PhpValue::Null,
            builtin: PhpValue::Null,
            dynamic: Vec::new(),
        }
    }
}

impl TaxonomyState {
    /// The field of a declared property.
    fn slot(&mut self, prop: &[u8]) -> Option<&mut PhpValue> {
        Some(match prop {
            b"name" => &mut self.name,
            b"label" => &mut self.label,
            b"labels" => &mut self.labels,
            b"description" => &mut self.description,
            b"public" => &mut self.public,
            b"publicly_queryable" => &mut self.publicly_queryable,
            b"hierarchical" => &mut self.hierarchical,
            b"show_ui" => &mut self.show_ui,
            b"show_in_menu" => &mut self.show_in_menu,
            b"show_in_nav_menus" => &mut self.show_in_nav_menus,
            b"show_tagcloud" => &mut self.show_tagcloud,
            b"show_in_quick_edit" => &mut self.show_in_quick_edit,
            b"show_admin_column" => &mut self.show_admin_column,
            b"meta_box_cb" => &mut self.meta_box_cb,
            b"meta_box_sanitize_cb" => &mut self.meta_box_sanitize_cb,
            b"object_type" => &mut self.object_type,
            b"cap" => &mut self.cap,
            b"rewrite" => &mut self.rewrite,
            b"query_var" => &mut self.query_var,
            b"update_count_callback" => &mut self.update_count_callback,
            b"show_in_rest" => &mut self.show_in_rest,
            b"rest_base" => &mut self.rest_base,
            b"rest_namespace" => &mut self.rest_namespace,
            b"rest_controller_class" => &mut self.rest_controller_class,
            b"rest_controller" => &mut self.rest_controller,
            b"default_term" => &mut self.default_term,
            b"sort" => &mut self.sort,
            b"args" => &mut self.args,
            b"_builtin" => &mut self.builtin,
            _ => return None,
        })
    }

    /// The declared properties' values, in [`PROPERTIES`] order.
    fn declared_values(&self) -> [&PhpValue; 29] {
        [
            &self.name,
            &self.label,
            &self.labels,
            &self.description,
            &self.public,
            &self.publicly_queryable,
            &self.hierarchical,
            &self.show_ui,
            &self.show_in_menu,
            &self.show_in_nav_menus,
            &self.show_tagcloud,
            &self.show_in_quick_edit,
            &self.show_admin_column,
            &self.meta_box_cb,
            &self.meta_box_sanitize_cb,
            &self.object_type,
            &self.cap,
            &self.rewrite,
            &self.query_var,
            &self.update_count_callback,
            &self.show_in_rest,
            &self.rest_base,
            &self.rest_namespace,
            &self.rest_controller_class,
            &self.rest_controller,
            &self.default_term,
            &self.sort,
            &self.args,
            &self.builtin,
        ]
    }

    /// `$taxonomy->$prop`: a declared property's value, or a dynamic one's; `None` for a property it lacks.
    pub fn get(&self, prop: &[u8]) -> Option<&PhpValue> {
        if let Some(i) = PROPERTIES.iter().position(|p| p.as_bytes() == prop) {
            return Some(self.declared_values()[i]);
        }
        self.dynamic
            .iter()
            .find(|(key, _)| key_is(key, prop))
            .map(|(_, value)| value)
    }

    /// `$taxonomy->$prop = $value`: a declared property's field, or a dynamic property replaced where it stands or
    /// appended.
    pub fn set(&mut self, prop: &[u8], value: PhpValue) {
        if let Some(field) = self.slot(prop) {
            *field = value;
            return;
        }
        match self.dynamic.iter_mut().find(|(key, _)| key_is(key, prop)) {
            Some((_, slot)) => *slot = value,
            None => self.dynamic.push((PhpKey::Str(prop.to_vec()), value)),
        }
    }

    /// `get_object_vars( $taxonomy )`: the declared properties in [`PROPERTIES`] order, then the dynamic ones.
    pub fn properties(&self) -> Vec<(PhpKey, PhpValue)> {
        PROPERTIES
            .iter()
            .zip(self.declared_values())
            .map(|(name, value)| (PhpKey::Str(name.as_bytes().to_vec()), value.clone()))
            .chain(self.dynamic.iter().cloned())
            .collect()
    }

    /// A state from an object's properties, as [`properties`](Self::properties) gives them (any order).
    pub fn from_properties(properties: Vec<(PhpKey, PhpValue)>) -> Self {
        let mut state = Self::default();
        for (key, value) in properties {
            match &key {
                PhpKey::Str(name) => state.set(&name.clone(), value),
                PhpKey::Int(_) => state.dynamic.push((key, value)),
            }
        }
        state
    }

    /// The state as a `WP_Taxonomy` object.
    pub fn to_php(&self) -> PhpValue {
        PhpValue::Object {
            class: "WP_Taxonomy".into(),
            properties: self.properties(),
        }
    }
}

fn key_is(key: &PhpKey, prop: &[u8]) -> bool {
    match key {
        PhpKey::Str(s) => s == prop,
        PhpKey::Int(i) => i.to_string().as_bytes() == prop,
    }
}

/// A registered taxonomy: its name (the key `$wp_taxonomies` holds it under) and its object's properties.
#[derive(Debug, Clone, PartialEq)]
pub struct TaxonomyObject {
    /// The registry's key, as a name.
    pub name: TaxonomyName,
    /// The object's properties.
    pub state: TaxonomyState,
}
