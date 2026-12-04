//! The translations WordPress.org offers, as the general settings page lists them.

/// One language WordPress.org has a translation for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailableTranslation {
    /// The locale, for example `de_DE`.
    pub language: String,
    /// The language's name in English.
    pub english_name: String,
    /// The language's name in itself.
    pub native_name: String,
    /// The ISO 639 codes.
    pub iso: Vec<String>,
}

/// `wp_get_available_translations()`.
pub trait AvailableTranslations {
    /// The offered translations, in the order WordPress answers; empty when the list cannot be fetched.
    fn available_translations(&self) -> Vec<AvailableTranslation>;
}
