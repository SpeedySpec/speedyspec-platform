//! The conformance suites pass against a reference memory store and a toy keyring, so a failing adapter is the
//! adapter's fault.
#![cfg(feature = "conformance")]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use speedyspec_secrets_contracts::conformance::{keyring_suite, storage_suite};
use speedyspec_secrets_contracts::{
    DataKey, Keyring, Scope, SealedRecord, SecretName, SecretStorage, SecretsError, WrappedKey,
};

#[derive(Default)]
struct Memory(RefCell<BTreeMap<(String, SecretName), SealedRecord>>);

impl SecretStorage for Memory {
    fn load(&self, scope: &Scope, name: &SecretName) -> Result<Option<SealedRecord>, SecretsError> {
        Ok(self
            .0
            .borrow()
            .get(&(scope.aad_label(), name.clone()))
            .cloned())
    }
    fn store(
        &self,
        scope: &Scope,
        name: &SecretName,
        record: &SealedRecord,
    ) -> Result<(), SecretsError> {
        self.0
            .borrow_mut()
            .insert((scope.aad_label(), name.clone()), record.clone());
        Ok(())
    }
    fn delete(&self, scope: &Scope, name: &SecretName) -> Result<bool, SecretsError> {
        Ok(self
            .0
            .borrow_mut()
            .remove(&(scope.aad_label(), name.clone()))
            .is_some())
    }
    fn names(&self, scope: &Scope) -> Result<Vec<SecretName>, SecretsError> {
        let label = scope.aad_label();
        Ok(self
            .0
            .borrow()
            .keys()
            .filter(|(s, _)| *s == label)
            .map(|(_, n)| n.clone())
            .collect())
    }
}

/// Not cryptography: an XOR pad and an FNV tag, both keyed by the scope, enough to exercise the suite.
struct Toy;

fn fnv(parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for b in *part {
            h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
        h = (h ^ 0xff).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn pad(scope: &Scope, i: usize) -> u8 {
    fnv(&[scope.aad_label().as_bytes(), &i.to_be_bytes()]).to_be_bytes()[0] | 1
}

impl Keyring for Toy {
    fn id(&self) -> &str {
        "toy"
    }
    fn wrap(&self, scope: &Scope, key: &DataKey) -> Result<WrappedKey, SecretsError> {
        let mut bytes: Vec<u8> = key
            .as_bytes()
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ pad(scope, i))
            .collect();
        let tag = fnv(&[scope.aad_label().as_bytes(), &bytes]);
        bytes.extend_from_slice(&tag.to_be_bytes());
        Ok(WrappedKey {
            keyring: "toy".to_owned(),
            key_id: "1".to_owned(),
            bytes,
        })
    }
    fn unwrap(&self, scope: &Scope, wrapped: &WrappedKey) -> Result<DataKey, SecretsError> {
        if wrapped.key_id != "1" {
            return Err(SecretsError::KeyMismatch);
        }
        let (body, tag) = wrapped
            .bytes
            .split_at_checked(32)
            .ok_or(SecretsError::Tampered)?;
        if tag != fnv(&[scope.aad_label().as_bytes(), body]).to_be_bytes() {
            return Err(SecretsError::Tampered);
        }
        Ok(DataKey::from_bytes(core::array::from_fn(|i| {
            body[i] ^ pad(scope, i)
        })))
    }
    fn rewrap(&self, scope: &Scope, wrapped: &WrappedKey) -> Result<WrappedKey, SecretsError> {
        self.wrap(scope, &self.unwrap(scope, wrapped)?)
    }
    fn fingerprint(&self, scope: &Scope, value: &[u8]) -> Result<String, SecretsError> {
        Ok(format!(
            "{:016x}",
            fnv(&[b"fp", scope.aad_label().as_bytes(), value])
        ))
    }
}

#[test]
fn memory_storage_passes() {
    storage_suite(|| Rc::new(Memory::default()));
}

#[test]
fn toy_keyring_passes() {
    keyring_suite(|| Rc::new(Toy));
}

#[test]
#[should_panic(expected = "storage check `delete_twice` failed")]
fn a_broken_storage_fails() {
    struct AlwaysDeletes(Memory);
    impl SecretStorage for AlwaysDeletes {
        fn load(&self, s: &Scope, n: &SecretName) -> Result<Option<SealedRecord>, SecretsError> {
            self.0.load(s, n)
        }
        fn store(&self, s: &Scope, n: &SecretName, r: &SealedRecord) -> Result<(), SecretsError> {
            self.0.store(s, n, r)
        }
        fn delete(&self, s: &Scope, n: &SecretName) -> Result<bool, SecretsError> {
            self.0.delete(s, n).map(|_| true)
        }
        fn names(&self, s: &Scope) -> Result<Vec<SecretName>, SecretsError> {
            self.0.names(s)
        }
    }
    storage_suite(|| Rc::new(AlwaysDeletes(Memory::default())));
}
