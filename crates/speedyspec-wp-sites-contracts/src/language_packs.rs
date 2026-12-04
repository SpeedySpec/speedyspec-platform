//! Language packs (wp-admin/includes/translation-install.php).

use speedyspec_wp_users_contracts::UserError;

/// Installing language packs.
pub trait LanguagePacks {
    /// `wp_can_install_language_pack()`.
    fn can_install(&self) -> Result<bool, UserError>;

    /// `wp_download_language_pack()`: the locale installed, or `None` when it could not be.
    fn download(&self, locale: &str) -> Result<Option<String>, UserError>;
}
