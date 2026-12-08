//! Settings errors a save collects.

/// One settings error, as `add_settings_error()` records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsError {
    /// The setting the error belongs to.
    pub setting: String,
    /// The error code.
    pub code: String,
    /// The message shown to the user.
    pub message: String,
    /// The notice kind: `error`, `success`, `warning` or `info`.
    pub kind: String,
}

/// The settings errors (`$wp_settings_errors`).
pub trait SettingsErrors {
    /// `add_settings_error()`.
    fn add(&self, error: SettingsError);

    /// `get_settings_errors()` for every setting, without running a sanitize.
    fn all(&self) -> Vec<SettingsError>;
}
