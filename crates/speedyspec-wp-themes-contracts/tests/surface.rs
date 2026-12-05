//! The port is object-safe and keyed.

use std::rc::Rc;

use speedyspec_php_serialize::PhpValue;

use speedyspec_wp_filesystem_contracts::Resolved;
use speedyspec_wp_themes_contracts::{
    THEMES, ThemeData, ThemeDeleteOutcome, ThemeError, Themes, keys,
};

struct Fake;

impl Themes for Fake {
    fn get(&self, stylesheet: &str) -> Option<ThemeData> {
        (stylesheet == "twentytwentyfive").then(|| ThemeData {
            stylesheet: stylesheet.to_owned(),
            ..ThemeData::default()
        })
    }
    fn all(&self) -> Vec<ThemeData> {
        Vec::new()
    }
    fn broken(&self) -> Vec<ThemeData> {
        Vec::new()
    }
    fn stylesheet(&self) -> String {
        "twentytwentyfive".to_owned()
    }
    fn template(&self) -> String {
        "twentytwentyfive".to_owned()
    }
    fn installed_folders(&self) -> Vec<String> {
        vec!["twentytwentyfive".to_owned()]
    }
    fn validate_requirements(&self, _stylesheet: &str) -> Result<(), ThemeError> {
        Ok(())
    }
    fn switch(&self, stylesheet: &str) -> Result<(), ThemeError> {
        Err(ThemeError {
            code: "theme_not_found".to_owned(),
            message: format!("{stylesheet} is missing."),
            data: PhpValue::Null,
        })
    }
    fn resume(&self, _stylesheet: &str, _redirect: &str) -> Result<(), ThemeError> {
        Ok(())
    }
    fn delete(&self, _stylesheet: &str, credentials: &Resolved) -> ThemeDeleteOutcome {
        match credentials {
            Resolved::Direct => ThemeDeleteOutcome::Deleted,
            Resolved::Credentials(_) => ThemeDeleteOutcome::CredentialsNeeded,
        }
    }
    fn clean_cache(&self, _clear_update_cache: bool) {}
    fn editable_files(&self, _stylesheet: &str) -> Vec<String> {
        vec!["style.css".to_owned()]
    }
}

#[test]
fn themes_port_is_object_safe_and_keyed() {
    assert_eq!(THEMES, "SpeedySpec\\WpThemes\\Themes");
    assert_eq!(keys::THEMES, THEMES);

    let port: Rc<dyn Themes> = Rc::new(Fake);
    assert_eq!(
        port.get("twentytwentyfive").map(|t| t.stylesheet),
        Some("twentytwentyfive".to_owned())
    );
    assert!(port.get("missing").is_none());
    assert_eq!(
        port.delete("x", &Resolved::Direct),
        ThemeDeleteOutcome::Deleted
    );
    assert_eq!(port.switch("x").unwrap_err().code, "theme_not_found");
}
