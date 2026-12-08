//! The failure the settings ports report.

/// Why a settings port could not answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsApiError {
    /// A filter or action callback failed.
    Hook(String),
    /// The database failed.
    Db(String),
    /// PHP raised an error or exception.
    Php(String),
}

impl std::fmt::Display for SettingsApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Hook(m) => write!(f, "settings hook error: {m}"),
            Self::Db(m) => write!(f, "settings database error: {m}"),
            Self::Php(m) => write!(f, "settings PHP error: {m}"),
        }
    }
}

impl std::error::Error for SettingsApiError {}
