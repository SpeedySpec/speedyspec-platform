//! Where registered taxonomies are read from.

use speedyspec_php_serialize::PhpValue;

use crate::{TaxonomyError, TaxonomyName, TaxonomyObject};

/// One taxonomy's row of [`Taxonomies::fields`]: its name, and each named property, `None` where `isset()` is
/// false.
pub type FieldRow = (TaxonomyName, Vec<Option<PhpValue>>);

/// The taxonomy registry as a source to read (Strategy): PHP's `$wp_taxonomies` during a PHP request, where it is
/// authoritative and a plugin's later change to an object must be seen, or the Rust registry on a native path with
/// no PHP.
///
/// It is read-only. Registering writes to whichever registry is live; the rules that do so live in the
/// implementation.
pub trait Taxonomies {
    /// `$wp_taxonomies[ $name ]`, looked up by exact bytes (`taxonomy_exists()`'s `isset()`, taxonomy.php L387).
    fn taxonomy(&self, name: &[u8]) -> Result<Option<TaxonomyObject>, TaxonomyError>;

    /// Every registered taxonomy, in registration order.
    fn taxonomies(&self) -> Result<Vec<TaxonomyObject>, TaxonomyError>;

    /// `isset( $wp_taxonomies[ $name ] )`: whether `name` is registered, without reading its object (the check
    /// `taxonomy_exists()` and `get_taxonomy()` make on nearly every taxonomy call).
    fn exists(&self, name: &[u8]) -> Result<bool, TaxonomyError>;

    /// One property of one registered taxonomy (`$wp_taxonomies[ $name ]->$field`): `Some` where it is set, `None`
    /// where it is null or missing, or the taxonomy is not registered. Read without the rest of the object.
    fn field(&self, name: &[u8], field: &str) -> Result<Option<PhpValue>, TaxonomyError>;

    /// Each registered taxonomy's named properties only, in registration order: `Some` where
    /// `isset( $taxonomy->$field )` holds, `None` where the property is null or missing. `wp_filter_object_list()`
    /// and `get_object_taxonomies()` read through it, so a source over PHP converts only what they name.
    fn fields(&self, fields: &[&str]) -> Result<Vec<FieldRow>, TaxonomyError>;
}
