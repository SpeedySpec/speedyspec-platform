//! What the admin answers ask of a list table, and what they get back.

use std::collections::BTreeMap;

use speedyspec_operation_contracts::Value;

/// A classic list table class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListTable {
    /// `WP_Posts_List_Table`.
    Posts,
    /// `WP_Media_List_Table`.
    Media,
    /// `WP_Terms_List_Table`.
    Terms,
    /// `WP_Comments_List_Table`.
    Comments,
    /// `WP_Links_List_Table`.
    Links,
}

/// One part of a list table's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListPart {
    /// `"row"`: the reference's row object for one item (posts, terms, comments). `level` is the term's depth in a
    /// hierarchical list.
    Row {
        /// The item's id.
        id: u64,
        /// The depth, for a hierarchical list.
        level: Option<u32>,
    },
    /// `"rows"`: several rows, in the given order (comments answers). The part answers an object keyed by the id
    /// as a string; an id is absent when its row is not listed.
    Rows {
        /// The ids, in the order the answer lists them.
        ids: Vec<u64>,
    },
    /// `"items"`: the prepared page of rows (`GET` comments).
    Items,
    /// `"pagination"`: `wp_admin_list_table_pagination($table, $path)`.
    Pagination {
        /// The path the pagination links are built against.
        path: String,
    },
    /// `"views"` and `"viewsHtml"`.
    Views,
    /// `"parentOptions"`: `wp_admin_terms_parent_dropdown($taxonomy, $context)`.
    ParentOptions {
        /// The dropdown's context.
        context: String,
    },
    /// `"columns"`, `"hidden"`, `"sortable"` and `"primary"`.
    Columns,
    /// A named part an area plan adds. The plan that requests it documents it: the terms plan (7B) names
    /// `parentRow`; the comments, links and media plan (7C) names `caption`, `classes`, `bulkActions`, `filters`,
    /// `search`, `screenOptions`, `extra`, `bubble`, `commentStatus` and `mode`, and the Comments list's `title`,
    /// `author`, `menuCounts`, `messages`, `heading`, `replyForm` and `hotkeys`.
    Extra(String),
}

/// A request to build parts of a list table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRequest {
    /// Which table.
    pub table: ListTable,
    /// The classic screen to enter (`edit-post`, `upload`, `edit-tags`, `edit-comments`, `link-manager`).
    pub screen_id: String,
    /// The scalar list query, in input order.
    pub query: Vec<(String, String)>,
    /// The parts to build.
    pub parts: Vec<ListPart>,
}

/// The built parts: a part key to the reference's JSON for it. A part that could not be built is absent (the
/// reference's null).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListParts(pub BTreeMap<String, Value>);
