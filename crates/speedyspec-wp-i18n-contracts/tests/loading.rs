//! The loading ports are object-safe, their keys are the container's names, and the file data starts empty.

use std::rc::Rc;

use speedyspec_wp_i18n_contracts::{
    LoadContext, Notices, PortError, TextDomainRegistry, ThemeDirectories, TranslationFileData,
    keys,
};

struct Fake;

impl TextDomainRegistry for Fake {
    fn get(&self, _domain: &str, _locale: &str) -> Result<Option<String>, PortError> {
        Ok(None)
    }
    fn has(&self, _domain: &str) -> Result<bool, PortError> {
        Ok(false)
    }
    fn set(&self, _domain: &str, _locale: &str, _path: Option<&str>) -> Result<(), PortError> {
        Ok(())
    }
    fn set_custom_path(&self, _domain: &str, _path: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn language_files_from_path(&self, _path: &str) -> Result<Vec<String>, PortError> {
        Ok(Vec::new())
    }
}

impl ThemeDirectories for Fake {
    fn template(&self) -> Result<String, PortError> {
        Ok("parent".into())
    }
    fn stylesheet(&self) -> Result<String, PortError> {
        Ok("child".into())
    }
}

impl LoadContext for Fake {
    fn is_multisite(&self) -> Result<bool, PortError> {
        Ok(true)
    }
    fn installing_network(&self) -> Result<bool, PortError> {
        Ok(false)
    }
    fn admin_strings_wanted(&self) -> Result<bool, PortError> {
        Ok(true)
    }
    fn is_network_admin(&self) -> Result<bool, PortError> {
        Ok(false)
    }
    fn lang_dir(&self) -> Result<String, PortError> {
        Ok("/lang".into())
    }
}

impl Notices for Fake {
    fn doing_it_wrong(
        &self,
        _function: &str,
        _message: &str,
        _version: &str,
    ) -> Result<(), PortError> {
        Ok(())
    }
    fn deprecated_argument(&self, _function: &str, _version: &str) -> Result<(), PortError> {
        Ok(())
    }
}

#[test]
fn every_loading_port_is_object_safe() {
    let registry: Rc<dyn TextDomainRegistry> = Rc::new(Fake);
    let themes: Rc<dyn ThemeDirectories> = Rc::new(Fake);
    let context: Rc<dyn LoadContext> = Rc::new(Fake);
    let notices: Rc<dyn Notices> = Rc::new(Fake);

    assert_eq!(registry.get("d", "de_DE").unwrap(), None);
    assert!(!registry.has("d").unwrap());
    registry.set("d", "de_DE", Some("/p")).unwrap();
    registry.set_custom_path("d", "/p").unwrap();
    assert!(registry.language_files_from_path("/p").unwrap().is_empty());
    assert_eq!(themes.template().unwrap(), "parent");
    assert_eq!(themes.stylesheet().unwrap(), "child");
    assert!(context.is_multisite().unwrap());
    assert!(!context.installing_network().unwrap());
    assert!(context.admin_strings_wanted().unwrap());
    assert!(!context.is_network_admin().unwrap());
    assert_eq!(context.lang_dir().unwrap(), "/lang");
    notices.doing_it_wrong("f", "m", "6.7.0").unwrap();
    notices.deprecated_argument("f", "6.7.0").unwrap();
}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(
        keys::TEXT_DOMAIN_REGISTRY,
        "SpeedySpec\\WpI18n\\TextDomainRegistry"
    );
    assert_eq!(
        keys::THEME_DIRECTORIES,
        "SpeedySpec\\WpI18n\\ThemeDirectories"
    );
    assert_eq!(keys::LOAD_CONTEXT, "SpeedySpec\\WpI18n\\LoadContext");
    assert_eq!(keys::NOTICES, "SpeedySpec\\WpI18n\\Notices");
}

#[test]
fn translation_file_data_defaults_to_four_empty_strings() {
    let data = TranslationFileData::default();
    assert_eq!(data.pot_creation_date, "");
    assert_eq!(data.po_revision_date, "");
    assert_eq!(data.project_id_version, "");
    assert_eq!(data.x_generator, "");
}
