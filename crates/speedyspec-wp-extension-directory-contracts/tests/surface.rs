//! The port is object-safe and keyed, and an error is a plain value.

use speedyspec_php_serialize::PhpValue;

use speedyspec_wp_extension_directory_contracts::{
    DirectoryError, EXTENSION_DIRECTORY, ExtensionDirectory, keys,
};

struct Fake;

impl ExtensionDirectory for Fake {
    fn plugin_information(
        &self,
        slug: &str,
        _fields: &PhpValue,
    ) -> Result<PhpValue, DirectoryError> {
        Ok(PhpValue::Str(slug.as_bytes().to_vec()))
    }
    fn query_themes(&self, _args: &PhpValue) -> Result<PhpValue, DirectoryError> {
        Err(DirectoryError {
            code: "themes_api_failed".to_owned(),
            message: "An unexpected error occurred.".to_owned(),
            data: PhpValue::Null,
        })
    }
    fn theme_information(
        &self,
        slug: &str,
        _fields: &PhpValue,
    ) -> Result<PhpValue, DirectoryError> {
        Ok(PhpValue::Str(slug.as_bytes().to_vec()))
    }
}

#[test]
fn ports_are_object_safe_and_keyed() {
    let directory: Box<dyn ExtensionDirectory> = Box::new(Fake);
    let fields = PhpValue::Array(Vec::new());
    assert_eq!(
        directory.plugin_information("akismet", &fields),
        Ok(PhpValue::Str(b"akismet".to_vec()))
    );
    assert_eq!(
        directory.theme_information("twentytwentyfive", &fields),
        Ok(PhpValue::Str(b"twentytwentyfive".to_vec()))
    );
    let error = directory.query_themes(&fields).unwrap_err();
    assert_eq!(error.code, "themes_api_failed");
    assert_eq!(error.clone(), error);

    assert_eq!(
        EXTENSION_DIRECTORY,
        "SpeedySpec\\WpExtensionDirectory\\ExtensionDirectory"
    );
    assert_eq!(keys::EXTENSION_DIRECTORY, EXTENSION_DIRECTORY);
}
