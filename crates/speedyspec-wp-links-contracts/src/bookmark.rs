//! The bookmark value: a plain object with no handle and no storage.

/// A link: `get_bookmark( $id, OBJECT, 'raw' )`.
#[derive(Clone, Debug, PartialEq)]
pub struct Bookmark {
    /// `link_id`.
    pub id: u64,
    /// `link_url`.
    pub url: String,
    /// `link_name`.
    pub name: String,
    /// `link_image`.
    pub image: String,
    /// `link_target`.
    pub target: String,
    /// `link_description`.
    pub description: String,
    /// `link_visible`: `"Y"` or `"N"`.
    pub visible: String,
    /// `link_owner`.
    pub owner: u64,
    /// `link_rating`.
    pub rating: i64,
    /// `link_updated`.
    pub updated: String,
    /// `link_rel`.
    pub rel: String,
    /// `link_notes`.
    pub notes: String,
    /// `link_rss`.
    pub rss: String,
    /// `link_category`: the ids of the link's categories.
    pub categories: Vec<u64>,
}
