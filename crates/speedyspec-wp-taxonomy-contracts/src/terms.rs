//! The term reads and writes the admin makes.

use speedyspec_php_serialize::PhpValue;

use crate::TaxonomyError;

/// A `WP_Term` as `get_term()` gives it (filter `raw`).
#[derive(Debug, Clone, PartialEq)]
pub struct Term {
    /// `term_id`.
    pub term_id: u64,
    /// `name`.
    pub name: String,
    /// `slug`.
    pub slug: String,
    /// `term_group`.
    pub term_group: i64,
    /// `term_taxonomy_id`.
    pub term_taxonomy_id: u64,
    /// `taxonomy`.
    pub taxonomy: String,
    /// `description`.
    pub description: String,
    /// `parent`, 0 for none.
    pub parent: u64,
    /// `count`.
    pub count: u64,
}

/// A `WP_Error`'s first code and message (English, as WordPress gives them) and its data.
#[derive(Debug, Clone, PartialEq)]
pub struct TermRefusal {
    /// The error's first code.
    pub code: String,
    /// The message under that code.
    pub message: String,
    /// The data under that code (`null` when none).
    pub data: PhpValue,
}

/// `get_term( $id, $taxonomy )` (taxonomy.php L998): a `WP_Term`, null, or a `WP_Error`. The admin treats each one
/// differently.
#[derive(Debug, Clone, PartialEq)]
pub enum TermLookup {
    /// A `WP_Term`.
    Found(Term),
    /// `null`: no such term.
    Missing,
    /// A `WP_Error` (an invalid taxonomy, for one).
    Refused(TermRefusal),
}

/// `wp_insert_term()` (L2587) and `wp_update_term()` (L3399) answer
/// `array( 'term_id' => …, 'term_taxonomy_id' => … )`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TermIds {
    /// `term_id`.
    pub term_id: u64,
    /// `term_taxonomy_id`.
    pub term_taxonomy_id: u64,
}

/// `wp_delete_term()` (L2141): true, false (no such term), 0 (the taxonomy's default term).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermDeleted {
    /// `true`.
    Deleted,
    /// `false`.
    Missing,
    /// `0`.
    DefaultTerm,
}

/// A write's refusal (the `WP_Error` WordPress returns) or a failure it cannot hide.
#[derive(Debug)]
pub enum TermWriteError {
    /// The `WP_Error`, as a value.
    Refused(TermRefusal),
    /// A failure the write cannot hide.
    Failed(TaxonomyError),
}

/// Term reads the admin makes (taxonomy.php, link-template.php).
pub trait Terms {
    /// `get_term( $id, $taxonomy )` (taxonomy.php L998).
    fn get(&self, term_id: u64, taxonomy: &str) -> Result<TermLookup, TaxonomyError>;

    /// `get_ancestors( $id, $taxonomy, 'taxonomy' )` (taxonomy.php L5163): the ids, nearest first.
    fn ancestors(&self, term_id: u64, taxonomy: &str) -> Result<Vec<u64>, TaxonomyError>;

    /// `get_terms()` (taxonomy.php L1367) with `taxonomy`, `name__like`, `fields` `names`, `hide_empty` false and
    /// `number`; a `number` of 0 asks for all.
    fn search_names(
        &self,
        taxonomy: &str,
        name_like: &str,
        number: u64,
    ) -> Result<Vec<String>, TaxonomyError>;

    /// `get_edit_term_link( $id, $taxonomy )` (link-template.php L1088), the filter `get_edit_term_link` inside;
    /// `None` where WordPress gives null.
    fn edit_link(&self, term_id: u64, taxonomy: &str) -> Result<Option<String>, TaxonomyError>;
}

/// Term writes (Repository). `name` and `args` arrive slashed, as `wp_insert_term()` and `wp_update_term()` take
/// them; every core hook (`pre_insert_term`, `created_term`, `edited_term`, `delete_term`, and the rest) fires
/// inside the implementation.
pub trait TermWrites {
    /// `wp_insert_term( $name, $taxonomy, $args )` (taxonomy.php L2587).
    fn insert(&self, name: &str, taxonomy: &str, args: PhpValue)
    -> Result<TermIds, TermWriteError>;

    /// `wp_update_term( $term_id, $taxonomy, $args )` (taxonomy.php L3399).
    fn update(
        &self,
        term_id: u64,
        taxonomy: &str,
        args: PhpValue,
    ) -> Result<TermIds, TermWriteError>;

    /// `wp_delete_term( $term_id, $taxonomy )` (taxonomy.php L2141).
    fn delete(&self, term_id: u64, taxonomy: &str) -> Result<TermDeleted, TermWriteError>;
}
