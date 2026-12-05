//! The theme port and its values.

use speedyspec_wp_filesystem_contracts::Resolved;

use crate::ThemeError;

/// A theme as `WP_Theme` describes it, read once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ThemeData {
    /// The theme's directory name (`get_stylesheet()` when it is the active theme).
    pub stylesheet: String,
    /// The parent's directory name, or the theme's own when it has no parent.
    pub template: String,
    /// `Name`.
    pub name: String,
    /// `Version`.
    pub version: String,
    /// `Author`.
    pub author: String,
    /// `AuthorURI`.
    pub author_uri: String,
    /// `Description`.
    pub description: String,
    /// `RequiresWP`.
    pub requires_wp: String,
    /// `RequiresPHP`.
    pub requires_php: String,
    /// The screenshot's URL, when the theme has one.
    pub screenshot: Option<String>,
    /// `Tags`.
    pub tags: Vec<String>,
    /// `WP_Theme::is_allowed()`: on a multisite, whether the network allows the theme.
    pub is_allowed: bool,
    /// `WP_Theme::is_block_theme()`.
    pub is_block_theme: bool,
    /// `WP_Theme::errors()`: why the theme is broken, when it is.
    pub errors: Option<ThemeError>,
    /// The parent's stylesheet, for a child theme.
    pub parent: Option<String>,
}

/// What `delete_theme()` answered: `true`, `false`, `null` or a `WP_Error`.
#[derive(Debug, Clone, PartialEq)]
pub enum ThemeDeleteOutcome {
    /// `true`: the theme was deleted.
    Deleted,
    /// `false`: the filesystem could not be reached or the directory could not be removed.
    Failed,
    /// `null`: the filesystem asked for credentials and the ones given did not work.
    CredentialsNeeded,
    /// A `WP_Error`.
    Error(ThemeError),
}

/// WordPress's theme API.
///
/// Every method says which WordPress function it stands for and which hooks that function fires inside, so an
/// implementation knows what it must fire.
pub trait Themes {
    /// `wp_get_theme( $stylesheet )`, answered only when `WP_Theme::exists()`.
    ///
    /// Hooks inside: none of its own.
    fn get(&self, stylesheet: &str) -> Option<ThemeData>;

    /// `wp_get_themes()`: the themes that load without errors.
    ///
    /// Hooks inside: `wp_cache_themes_persistently` (in `search_theme_directories()`, which reads and writes the
    /// `theme_roots` site transient, and in `WP_Theme`'s constructor).
    fn all(&self) -> Vec<ThemeData>;

    /// `wp_get_themes( array( 'errors' => true ) )`: the themes that have errors.
    ///
    /// Hooks inside: as [`Themes::all`].
    fn broken(&self) -> Vec<ThemeData>;

    /// `get_stylesheet()`: the active theme's stylesheet.
    ///
    /// Hooks inside: `stylesheet`, and the option read hooks of `get_option( 'stylesheet' )`.
    fn stylesheet(&self) -> String;

    /// `get_template()`: the active theme's template (its parent's stylesheet, or its own).
    ///
    /// Hooks inside: `template`, and the option read hooks of `get_option( 'template' )`.
    fn template(&self) -> String;

    /// `search_theme_directories()`, keys without a `/`: the theme directories installed.
    ///
    /// Hooks inside: `wp_cache_themes_persistently` (it reads and writes the `theme_roots` site transient).
    fn installed_folders(&self) -> Vec<String>;

    /// `validate_theme_requirements( $stylesheet )`: whether the theme needs a newer WordPress or PHP.
    ///
    /// Hooks inside: `validate_theme_requirements`.
    fn validate_requirements(&self, stylesheet: &str) -> Result<(), ThemeError>;

    /// `wp_get_sidebars_widgets()` when the sidebars are unset, then `switch_theme( $stylesheet )`.
    ///
    /// Hooks inside: first `validate_theme_requirements` (`switch_theme()` runs `validate_theme_requirements()`
    /// and `wp_die()`s on an error), then `switch_theme`, and the option hooks of the `template`, `stylesheet`,
    /// `current_theme` and `theme_mods_*` writes. `after_switch_theme` fires on the next load.
    fn switch(&self, stylesheet: &str) -> Result<(), ThemeError>;

    /// `resume_theme( $stylesheet, $redirect )`: when `$redirect` is not empty, loads the paused theme's
    /// `functions.php` to see whether it is fatal, then removes the theme from the paused themes. It does not
    /// switch themes. The error is `could_not_resume_theme`.
    ///
    /// Hooks inside: none of its own besides `wp_redirect`'s and the theme's own load-time hooks.
    fn resume(&self, stylesheet: &str, redirect: &str) -> Result<(), ThemeError>;

    /// `delete_theme( $stylesheet )`. Its `request_filesystem_credentials` call still fires and is answered with
    /// `credentials`.
    ///
    /// Hooks inside: `request_filesystem_credentials`, `delete_theme` and `deleted_theme`.
    fn delete(&self, stylesheet: &str, credentials: &Resolved) -> ThemeDeleteOutcome;

    /// `wp_clean_themes_cache( $clear_update_cache )`.
    ///
    /// Hooks inside: none of its own; it deletes the `update_themes` site transient when asked, which fires the
    /// transient hooks.
    fn clean_cache(&self, clear_update_cache: bool);

    /// `WP_Theme::get_files()` over the extensions of `wp_get_theme_file_editable_extensions()`.
    ///
    /// Hooks inside: `wp_theme_editor_filetypes` (in `wp_get_theme_file_editable_extensions()`) and
    /// `theme_scandir_exclusions` (in `WP_Theme::get_files()`).
    fn editable_files(&self, stylesheet: &str) -> Vec<String>;
}
