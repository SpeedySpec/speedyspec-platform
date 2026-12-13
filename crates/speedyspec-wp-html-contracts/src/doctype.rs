//! `WP_HTML_Doctype_Info`.

/// The compatibility mode a DOCTYPE indicates: `$indicated_compatibility_mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompatMode {
    /// `'no-quirks'`.
    NoQuirks,
    /// `'limited-quirks'`.
    LimitedQuirks,
    /// `'quirks'`.
    Quirks,
}

impl CompatMode {
    /// The name WordPress uses: `'no-quirks'`, `'limited-quirks'` or `'quirks'`.
    pub const fn as_str(self) -> &'static str {
        match self {
            CompatMode::NoQuirks => "no-quirks",
            CompatMode::LimitedQuirks => "limited-quirks",
            CompatMode::Quirks => "quirks",
        }
    }
}

/// `WP_HTML_Doctype_Info`: what a DOCTYPE token says. `None` is a missing field, which the HTML specification keeps
/// apart from an empty one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DoctypeInfo {
    /// The DOCTYPE's name, lower-cased.
    pub name: Option<Vec<u8>>,
    /// The public identifier, as written.
    pub public_identifier: Option<Vec<u8>>,
    /// The system identifier, as written.
    pub system_identifier: Option<Vec<u8>>,
    /// The compatibility mode the DOCTYPE indicates.
    pub indicated_compatibility_mode: CompatMode,
}
