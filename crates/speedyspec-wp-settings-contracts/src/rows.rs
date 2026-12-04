//! The options table's rows.

use crate::SettingsApiError;

/// One row of the options table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionRow {
    /// `option_name`.
    pub name: String,
    /// `option_value`, as stored.
    pub value: String,
}

/// Reads the options table.
pub trait OptionRows {
    /// Every row, `ORDER BY option_name`.
    fn all(&self) -> Result<Vec<OptionRow>, SettingsApiError>;
}
