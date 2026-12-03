//! The text domain directories port is object-safe and its key is the container's name.

use speedyspec_wp_i18n_contracts::{PortError, TextDomainDirectories, keys};

struct Fake;

impl TextDomainDirectories for Fake {
    fn directory(&self, domain: &str, locale: &str) -> Result<Option<String>, PortError> {
        match domain {
            "plugin" => Ok(Some(format!("/lang/plugins/{locale}/"))),
            "broken" => Err(PortError::message("callback threw")),
            _ => Ok(None),
        }
    }
}

#[test]
fn the_port_is_object_safe_and_answers_directory_none_or_error() {
    let directories: Box<dyn TextDomainDirectories> = Box::new(Fake);
    assert_eq!(
        directories.directory("plugin", "de_DE").unwrap().as_deref(),
        Some("/lang/plugins/de_DE/")
    );
    assert_eq!(directories.directory("unknown", "de_DE").unwrap(), None);
    assert!(directories.directory("broken", "de_DE").is_err());
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(
        keys::TEXT_DOMAIN_DIRECTORIES,
        "SpeedySpec\\WpI18n\\TextDomainDirectories"
    );
}
