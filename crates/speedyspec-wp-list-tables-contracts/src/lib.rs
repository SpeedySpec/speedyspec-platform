#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The classic list tables, as the admin answers use them. [`ListTables`] is a Facade: one call enters the screen,
//! runs an isolated main query, prepares the table and builds the parts asked for.

mod error;
mod request;

pub mod keys;

pub use error::ListTableError;
pub use request::{ListPart, ListParts, ListRequest, ListTable};

/// The classic `WP_*_List_Table` classes behind one call.
pub trait ListTables {
    /// `wp_admin_with_list_table($screen_id, $class, $list, $build)`: enters the classic screen, runs an isolated
    /// main query, prepares the table, builds the asked parts and restores everything. A part that cannot be built
    /// is absent from the map (the reference's null).
    fn build(&self, request: &ListRequest) -> Result<ListParts, ListTableError>;
}
