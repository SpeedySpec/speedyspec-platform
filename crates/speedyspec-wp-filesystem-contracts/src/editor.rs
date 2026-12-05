//! The theme and plugin file editor, `wp_edit_theme_plugin_file()`.

use speedyspec_php_serialize::PhpValue;
use std::fmt;

use crate::credentials::Secret;

/// Which kind of file is edited, and its identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditTarget {
    /// A theme's stylesheet (its directory name).
    Theme(String),
    /// A plugin's main file (`dir/file.php`).
    Plugin(String),
}

/// One edit request, as `wp_edit_theme_plugin_file()` receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEdit {
    /// The theme or plugin the file belongs to.
    pub target: EditTarget,
    /// `file`: the path inside the theme or plugin.
    pub file: String,
    /// `newcontent`.
    pub new_content: String,
    /// `nonce`.
    pub nonce: String,
}

/// The credential the editor's loopback request to the site's own admin URL carries (a login cookie).
#[derive(Clone)]
pub struct LoopbackAuth {
    /// The cookie's name.
    pub cookie_name: String,
    /// The cookie's value.
    pub cookie_value: Secret,
}

impl fmt::Debug for LoopbackAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoopbackAuth")
            .field("cookie_name", &self.cookie_name)
            .field("cookie_value", &self.cookie_value)
            .finish()
    }
}

/// The `WP_Error` the editor returns.
#[derive(Debug, Clone, PartialEq)]
pub struct EditError {
    /// The `WP_Error` code.
    pub code: String,
    /// The `WP_Error` message.
    pub message: String,
    /// The error's data; it keeps `type`, `file`, `line` and `code` when PHP reported a problem in the file.
    pub data: PhpValue,
}

/// The theme and plugin file editor.
pub trait FileEditor {
    /// `wp_edit_theme_plugin_file( $args )`: writes the file, then checks it with loopback requests (a scrape of the
    /// edited file and of the site's front page), rolling back on an error.
    ///
    /// Fires `editable_extensions` (a plugin file; `wp_get_plugin_file_editable_extensions()`),
    /// `wp_theme_editor_filetypes` (a theme file; `wp_get_theme_file_editable_extensions()`),
    /// `https_local_ssl_verify` and the HTTP API's hooks (`http_request_args`, `pre_http_request`) for the loopback
    /// requests. The loopback runs against the site's own admin URL with `loopback` as its login cookie when one is
    /// given.
    fn edit(&self, edit: &FileEdit, loopback: Option<&LoopbackAuth>) -> Result<(), EditError>;
}
