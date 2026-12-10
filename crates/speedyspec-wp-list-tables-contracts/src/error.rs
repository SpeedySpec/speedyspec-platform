//! What the list tables port reports.

use std::fmt;

/// A failure building a list table.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ListTableError {
    /// The table could not be prepared: the screen could not be entered, the main query or `prepare_items()`
    /// failed. The admin answers it as `admin_list_table_failed`, status 500.
    Failed {
        /// The table's name, as the answer's message names it (`posts`, `media`, `terms`, `comments`, `links`).
        table: String,
    },
}

impl ListTableError {
    /// The error code the admin answer carries.
    pub fn code(&self) -> &'static str {
        match self {
            ListTableError::Failed { .. } => "admin_list_table_failed",
        }
    }

    /// The HTTP status the admin answer carries.
    pub fn status(&self) -> u16 {
        match self {
            ListTableError::Failed { .. } => 500,
        }
    }
}

impl fmt::Display for ListTableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ListTableError::Failed { table } => {
                write!(f, "The {table} list could not be prepared.")
            }
        }
    }
}

impl std::error::Error for ListTableError {}
