//! The `SecretsStore` surface: object safety, its container key, and the conformance suite over a test double.

use std::cell::RefCell;
use std::collections::BTreeMap;

use speedyspec_secrets_contracts::{
    SECRETS_STORE, Scope, Secret, SecretName, SecretsError, SecretsStore, Zeroizing,
};

/// A map from (scope, name) to the stored value, with the compare-and-swap collapsed to "only if absent".
#[derive(Default)]
struct Memory(RefCell<BTreeMap<(String, SecretName), Vec<u8>>>);

fn secret(value: &[u8]) -> Secret {
    Secret::new(
        Zeroizing::new(value.to_vec()),
        "0123456789abcdef".to_owned(),
    )
}

impl SecretsStore for Memory {
    fn get(&self, scope: &Scope, name: &SecretName) -> Result<Option<Secret>, SecretsError> {
        Ok(self
            .0
            .borrow()
            .get(&(scope.aad_label(), name.clone()))
            .map(|v| secret(v)))
    }

    fn get_or_create(
        &self,
        scope: &Scope,
        name: &SecretName,
        generate: &dyn Fn() -> Result<Zeroizing<Vec<u8>>, SecretsError>,
    ) -> Result<Secret, SecretsError> {
        let key = (scope.aad_label(), name.clone());
        if let Some(v) = self.0.borrow().get(&key) {
            return Ok(secret(v));
        }
        let fresh = generate()?;
        let mut map = self.0.borrow_mut();
        let stored = map.entry(key).or_insert_with(|| fresh.to_vec());
        Ok(secret(stored))
    }
}

#[test]
fn trait_is_object_safe() {
    let store: Box<dyn SecretsStore> = Box::new(Memory::default());
    let name = SecretName::new("object_safe").unwrap();
    let scope = Scope::Network { network: 1 };
    assert!(store.get(&scope, &name).unwrap().is_none());
}

#[test]
fn key_names_the_trait() {
    assert_eq!(SECRETS_STORE, "SpeedySpec\\Secrets\\SecretsStore");
}

#[cfg(feature = "conformance")]
#[test]
fn the_suite_passes_over_the_double() {
    use std::rc::Rc;

    use speedyspec_secrets_contracts::conformance::secrets_store_suite;

    secrets_store_suite(|| Rc::new(Memory::default()));
}
