//! The port is object-safe and keyed, and a `PluginFile` cannot be built by a caller.

use std::rc::Rc;

use speedyspec_php_serialize::PhpValue;

use speedyspec_wp_filesystem_contracts::Resolved;
use speedyspec_wp_plugins_contracts::{
    DeleteOutcome, PLUGINS, PluginData, PluginError, PluginFile, Plugins, keys,
};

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
        Ok(PluginFile::from_validated(file.to_owned()))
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
        PluginFile::for_tests("akismet/akismet.php").slug(),
        "akismet"
    );
    assert_eq!(PluginFile::for_tests("hello.php").slug(), "hello");
    assert_eq!(PluginFile::for_tests("hello.php").as_str(), "hello.php");
}
