//! The registry's arrays port is object-safe and works through `&mut dyn`.

use speedyspec_wp_i18n_contracts::{PortError, RegistryArrays, StoredPath};

#[derive(Default)]
struct Fake {
    current: Option<StoredPath>,
    custom: Option<String>,
}

impl RegistryArrays for Fake {
    fn current_isset(&self, _domain: &str) -> Result<bool, PortError> {
        Ok(self.current.is_some())
    }
    fn all_empty(&self, _domain: &str) -> Result<bool, PortError> {
        Ok(true)
    }
    fn custom_path(&self, _domain: &str) -> Result<Option<String>, PortError> {
        Ok(self.custom.clone())
    }
    fn current(&self, _domain: &str) -> Result<Option<StoredPath>, PortError> {
        Ok(self.current.clone())
    }
    fn set_all(&mut self, _d: &str, _l: &str, _p: Option<&str>) -> Result<(), PortError> {
        Ok(())
    }
    fn set_current(&mut self, _d: &str, path: Option<&str>) -> Result<(), PortError> {
        self.current = Some(path.map(str::to_owned));
        Ok(())
    }
    fn retain_found(&mut self, _d: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn unset_current(&mut self, _d: &str) -> Result<(), PortError> {
        self.current = None;
        Ok(())
    }
    fn set_custom_path(&mut self, _d: &str, path: &str) -> Result<(), PortError> {
        self.custom = Some(path.to_owned());
        Ok(())
    }
}

#[test]
fn the_port_works_through_a_trait_object() {
    let mut fake = Fake::default();
    let arrays: &mut dyn RegistryArrays = &mut fake;
    assert!(!arrays.current_isset("d").unwrap());
    arrays.set_current("d", None).unwrap();
    assert!(arrays.current_isset("d").unwrap());
    assert_eq!(arrays.current("d").unwrap(), Some(None));
    arrays.set_custom_path("d", "/c").unwrap();
    assert_eq!(arrays.custom_path("d").unwrap().as_deref(), Some("/c"));
    arrays.unset_current("d").unwrap();
    assert_eq!(arrays.current("d").unwrap(), None);
}
