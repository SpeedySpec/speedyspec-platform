//! The page dropdown and the post formats the settings pages read.

use crate::PostError;

/// One option of a page dropdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageChoice {
    /// The page id.
    pub value: u64,
    /// The label: the title, or `#%d (no title)`, through `list_pages`.
    pub label: String,
    /// How deep the page sits in the hierarchy.
    pub depth: u32,
}

/// Pages as a dropdown, as `wp_dropdown_pages()` builds it.
pub trait PageChoices {
    /// Whether `get_pages()` is non-empty.
    fn has_pages(&self) -> Result<bool, PostError>;

    /// Whether `get_posts( array( 'post_type' => 'page', 'post_status' => $statuses, 'numberposts' => 1 ) )` is
    /// non-empty: a page of one of `statuses` exists, whether or not the dropdown would list it (a child whose parent
    /// it leaves out counts). The query's hooks fire as `get_posts()` fires them.
    fn has_pages_with_status(&self, statuses: &[&str]) -> Result<bool, PostError>;

    /// The options of pages in `statuses`, in `Walker_PageDropdown`'s order.
    fn dropdown(&self, statuses: &[&str]) -> Result<Vec<PageChoice>, PostError>;
}

/// The post formats' names.
pub trait PostFormats {
    /// `get_post_format_strings()`: slug and label pairs, `standard` first.
    fn strings(&self) -> Vec<(String, String)>;
}
