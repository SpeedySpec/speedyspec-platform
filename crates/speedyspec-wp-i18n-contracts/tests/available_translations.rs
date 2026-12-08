//! The available-translations port is object-safe, its value is plain and its key is the container's name.

use std::rc::Rc;

use speedyspec_wp_i18n_contracts::{AvailableTranslation, AvailableTranslations, keys};

struct Fake;

impl AvailableTranslations for Fake {
    fn available_translations(&self) -> Vec<AvailableTranslation> {
        vec![AvailableTranslation {
            language: "de_DE".into(),
            english_name: "German".into(),
            native_name: "Deutsch".into(),
            iso: vec!["de".into(), "deu".into()],
        }]
    }
}

#[test]
fn the_port_is_object_safe() {
    let port: Rc<dyn AvailableTranslations> = Rc::new(Fake);
    let all = port.available_translations();
    assert_eq!(all[0].language, "de_DE");
    assert_eq!(all[0].clone(), all[0]);
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(
        keys::AVAILABLE_TRANSLATIONS,
        "SpeedySpec\\WpI18n\\AvailableTranslations"
    );
}
