//! The term dropdown the settings pages read.

use crate::TaxonomyError;

/// One option of a term dropdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermChoice {
    /// The term id.
    pub value: u64,
    /// The label: `list_cats` applied to the term name, tags stripped, entities decoded.
    pub label: String,
    /// How deep the term sits in the hierarchy.
    pub depth: u32,
}

/// A taxonomy's terms as a dropdown: `get_terms()` (`hide_empty` 0, `orderby` name, hierarchical) walked by
/// `Walker_CategoryDropdown`.
pub trait TermChoices {
    /// The options, in the walker's order.
    fn dropdown(&self, taxonomy: &str) -> Result<Vec<TermChoice>, TaxonomyError>;
}
