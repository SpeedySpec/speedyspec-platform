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

    /// Each registered taxonomy's named properties only, in registration order: `Some` where
    /// `isset( $taxonomy->$field )` holds, `None` where the property is null or missing. `wp_filter_object_list()`
    /// and `get_object_taxonomies()` read through it, so a source over PHP converts only what they name.
    fn fields(&self, fields: &[&str]) -> Result<Vec<FieldRow>, TaxonomyError>;
}
