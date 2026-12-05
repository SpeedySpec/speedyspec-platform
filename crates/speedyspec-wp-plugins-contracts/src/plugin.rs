//! The plugin port and its values.

use speedyspec_wp_filesystem_contracts::Resolved;

use crate::PluginError;

/// A plugin's path under the plugins directory, such as `akismet/akismet.php`, that [`Plugins::validate`] accepted.
///
/// The field is private: the only way to hold one is to ask a [`Plugins`] implementation to validate the path.
///
/// ```compile_fail
/// use speedyspec_wp_plugins_contracts::PluginFile;
/// let _ = PluginFile("x".into());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PluginFile(String);

impl PluginFile {
    /// Wraps a path `validate_plugin()` accepted.
    ///
    /// For [`Plugins`] implementations and test fakes; enable the `implement` feature only in adapter crates. Only
    /// an implementation calls this, after `validate_plugin()` succeeded. Callers get a file from
    /// [`Plugins::validate`].
    #[cfg(feature = "implement")]
    #[must_use]
    pub fn from_validated(file: String) -> Self {
        Self(file)
    }

    /// Wraps any path, without validating it. Tests only.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn for_tests(file: &str) -> Self {
        Self(file.to_owned())
    }

    /// The path, such as `akismet/akismet.php`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The plugin's slug, as `_wp_admin_plugin_slug()` reads it: the directory name, or for a single-file plugin the
    /// file name without `.php`.
    #[must_use]
    pub fn slug(&self) -> &str {
        match self.0.split_once('/') {
            Some((directory, _)) => directory,
            None => self.0.strip_suffix(".php").unwrap_or(&self.0),
        }
    }
}

/// A plugin's header, as `get_plugin_data()` and `get_plugins()` return it, with the keys named in snake case.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PluginData {
    /// The path under the plugins directory (the key `get_plugins()` returns it under).
    pub file: String,
    /// `Name`.
    pub name: String,
    /// `PluginURI`.
    pub plugin_uri: String,
    /// `Version`.
    pub version: String,
    /// `Description`.
    pub description: String,
    /// `Author`.
    pub author: String,
    /// `AuthorURI`.
    pub author_uri: String,
    /// `TextDomain`.
    pub text_domain: String,
    /// `DomainPath`.
    pub domain_path: String,
    /// `Network`: the plugin can only be network activated.
    pub network: bool,
    /// `RequiresWP`.
    pub requires_wp: String,
    /// `RequiresPHP`.
    pub requires_php: String,
    /// `UpdateURI`.
    pub update_uri: String,
    /// `RequiresPlugins`, as slugs.
    pub requires_plugins: Vec<String>,
    /// `Title`.
    pub title: String,
    /// `AuthorName`.
    pub author_name: String,
}

/// What `delete_plugins()` answered: `true`, `false`, `null` or a `WP_Error`.
#[derive(Debug, Clone, PartialEq)]
pub enum DeleteOutcome {
    /// `true`: the plugins were deleted.
    Deleted,
    /// `false`: the filesystem could not be reached or a file could not be removed.
    Failed,
    /// `null`: the filesystem asked for credentials and the ones given did not work.
    CredentialsNeeded,
    /// A `WP_Error`.
    Error(PluginError),
}

/// WordPress's plugin API.
///
/// Every method says which WordPress function it stands for and which hooks that function fires inside, so an
/// implementation knows what it must fire.
pub trait Plugins {
    /// `get_plugins()`, without the `all_plugins` filter (that one belongs to the list table).
    ///
    /// Hooks inside: `extra_plugin_headers` (through `get_plugin_data()`'s header read) for each plugin file.
    fn all(&self) -> Vec<PluginData>;

    /// `get_plugins( '/folder' )`: the plugins inside one directory of the plugins directory.
    ///
    /// Hooks inside: as [`Plugins::all`].
    fn in_folder(&self, folder: &str) -> Vec<PluginData>;

    /// `get_plugin_data( WP_PLUGIN_DIR/file )` with its defaults (`$markup = true`, `$translate = true`), which is
    /// where `title` and `author_name` come from.
    ///
    /// Hooks inside: `extra_plugin_headers`.
    fn data(&self, file: &PluginFile) -> PluginData;

    /// `validate_plugin()`: whether the path names a real plugin file under the plugins directory.
    ///
    /// Errors, by WordPress's own codes: `plugin_invalid` (`validate_file()` refused the path), `plugin_not_found`
    /// and `no_plugin_header`. Fires no hook of its own.
    fn validate(&self, file: &str) -> Result<PluginFile, PluginError>;

    /// `is_plugin_active()`. Fires no hook of its own.
    fn is_active(&self, file: &PluginFile) -> bool;

    /// `is_plugin_active_for_network()`. Fires no hook of its own.
    fn is_active_for_network(&self, file: &PluginFile) -> bool;

    /// `is_network_only_plugin()`: the plugin's `Network` header is set. Fires no hook of its own.
    fn is_network_only(&self, file: &PluginFile) -> bool;

    /// `activate_plugin( $file, '', $network_wide )`. It runs the plugin's code.
    ///
    /// Hooks inside: `activate_plugin`, `activate_{plugin}`, `activated_plugin`, `validate_plugin_requirements`
    /// (through `validate_plugin_requirements()`), and the option hooks of the `active_plugins` write.
    fn activate(&self, file: &PluginFile, network_wide: bool) -> Result<(), PluginError>;

    /// `deactivate_plugins( $files, false, $network_wide )`.
    ///
    /// Hooks inside: `deactivate_plugin`, `deactivate_{plugin}`, `deactivated_plugin`, and the option hooks of the
    /// `active_plugins` and `recently_activated` writes.
    fn deactivate(&self, files: &[PluginFile], network_wide: Option<bool>);

    /// `plugin_sandbox_scrape()` (its output dropped), then `resume_plugin()`: loads the paused plugin once, then
    /// reactivates it.
    ///
    /// Hooks inside: those of [`Plugins::activate`], and the plugin's own load-time hooks.
    fn resume(&self, file: &PluginFile) -> Result<(), PluginError>;

    /// `delete_plugins()`. Its `request_filesystem_credentials` call still fires and is answered with `credentials`.
    ///
    /// Hooks inside: `request_filesystem_credentials`, `pre_uninstall_plugin`, `uninstall_{plugin}`, `delete_plugin`
    /// and `deleted_plugin`.
    fn delete(&self, files: &[PluginFile], credentials: &Resolved) -> DeleteOutcome;

    /// `wp_clean_plugins_cache( $clear_update_cache )`.
    ///
    /// Hooks inside: none of its own; it deletes the `update_plugins` site transient when asked, which fires the
    /// transient hooks.
    fn clean_cache(&self, clear_update_cache: bool);

    /// `get_plugin_files()`: the plugin's files, relative to the plugins directory.
    ///
    /// Hooks inside: `plugin_files_exclusions`.
    fn files(&self, plugin: &PluginFile) -> Vec<String>;

    /// `wp_get_plugin_file_editable_extensions()`: the extensions the editor may change in the plugin.
    ///
    /// Hooks inside: `editable_extensions`.
    fn editable_extensions(&self, plugin: &PluginFile) -> Vec<String>;
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use speedyspec_php_serialize::PhpValue;

    use super::*;
    use crate::{PLUGINS, keys};

    struct Fake;

    impl Plugins for Fake {
        fn all(&self) -> Vec<PluginData> {
            vec![PluginData::default()]
        }
        fn in_folder(&self, _folder: &str) -> Vec<PluginData> {
            Vec::new()
        }
        fn data(&self, file: &PluginFile) -> PluginData {
            PluginData {
                file: file.as_str().to_owned(),
                ..PluginData::default()
            }
        }
        fn validate(&self, file: &str) -> Result<PluginFile, PluginError> {
            if file.contains("..") {
                return Err(PluginError {
                    code: "plugin_invalid".to_owned(),
                    message: "Invalid plugin path.".to_owned(),
                    data: PhpValue::Null,
                });
            }
            Ok(PluginFile(file.to_owned()))
        }
        fn is_active(&self, _file: &PluginFile) -> bool {
            true
        }
        fn is_active_for_network(&self, _file: &PluginFile) -> bool {
            false
        }
        fn is_network_only(&self, _file: &PluginFile) -> bool {
            false
        }
        fn activate(&self, _file: &PluginFile, _network_wide: bool) -> Result<(), PluginError> {
            Ok(())
        }
        fn deactivate(&self, _files: &[PluginFile], _network_wide: Option<bool>) {}
        fn resume(&self, _file: &PluginFile) -> Result<(), PluginError> {
            Ok(())
        }
        fn delete(&self, _files: &[PluginFile], credentials: &Resolved) -> DeleteOutcome {
            match credentials {
                Resolved::Direct => DeleteOutcome::Deleted,
                Resolved::Credentials(_) => DeleteOutcome::CredentialsNeeded,
            }
        }
        fn clean_cache(&self, _clear_update_cache: bool) {}
        fn files(&self, _plugin: &PluginFile) -> Vec<String> {
            Vec::new()
        }
        fn editable_extensions(&self, _plugin: &PluginFile) -> Vec<String> {
            vec!["php".to_owned()]
        }
    }

    #[test]
    fn plugins_port_is_object_safe_and_keyed() {
        assert_eq!(PLUGINS, "SpeedySpec\\WpPlugins\\Plugins");
        assert_eq!(keys::PLUGINS, PLUGINS);

        let port: Rc<dyn Plugins> = Rc::new(Fake);
        let file = port.validate("akismet/akismet.php").expect("valid");
        assert_eq!(port.data(&file).file, "akismet/akismet.php");
        assert_eq!(
            port.delete(&[file], &Resolved::Direct),
            DeleteOutcome::Deleted
        );
        assert_eq!(
            port.validate("../../wp-config.php").unwrap_err().code,
            "plugin_invalid"
        );
    }

    #[test]
    fn slug_is_the_directory_or_the_file_stem() {
        assert_eq!(
            PluginFile("akismet/akismet.php".to_owned()).slug(),
            "akismet"
        );
        assert_eq!(PluginFile("hello.php".to_owned()).slug(), "hello");
        assert_eq!(PluginFile("hello.php".to_owned()).as_str(), "hello.php");
    }
}
