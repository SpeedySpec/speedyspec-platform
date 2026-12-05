//! The WordPress.org plugin and theme directory.

use speedyspec_php_serialize::PhpValue;

use crate::DirectoryError;

/// `plugins_api()` and `themes_api()`.
///
/// `plugins_api()` fires `plugins_api_args`, `plugins_api` and `plugins_api_result`; `themes_api()` fires
/// `themes_api_args`, `themes_api` and `themes_api_result`. A plugin can answer from any of them, so an answer is
/// whatever PHP object or array the filters leave.
pub trait ExtensionDirectory {
    /// `plugins_api( 'plugin_information', [ 'slug' => $slug, 'fields' => $fields ] )`.
    fn plugin_information(&self, slug: &str, fields: &PhpValue)
    -> Result<PhpValue, DirectoryError>;

    /// `themes_api( 'query_themes', $args )`.
    fn query_themes(&self, args: &PhpValue) -> Result<PhpValue, DirectoryError>;

    /// `themes_api( 'theme_information', [ 'slug' => $slug, 'fields' => $fields ] )`.
    fn theme_information(&self, slug: &str, fields: &PhpValue) -> Result<PhpValue, DirectoryError>;
}
