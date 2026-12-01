//! The conformance suites pass against a reference memory store and a toy keyring, so a failing adapter is the
//! adapter's fault.
#![cfg(feature = "conformance")]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use speedyspec_secrets_contracts::conformance::{keyring_suite, storage_suite};
use speedyspec_secrets_contracts::{
    DataKey, Keyring, Scope, SealedRecord, SecretName, SecretStorage, SecretsError, WrappedKey,
    Zeroizing,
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
    fn store_if(
        &self,
        scope: &Scope,
        name: &SecretName,
        expected: Option<&SealedRecord>,
        record: &SealedRecord,
    ) -> Result<(), SecretsError> {
        let mut map = self.0.borrow_mut();
        let key = (scope.aad_label(), name.clone());
        if map.get(&key) != expected {
            return Err(SecretsError::Conflict);
        }
        map.insert(key, record.clone());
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

/// Not cryptography: a counter nonce, an XOR pad and an FNV tag, keyed by the scope, enough to exercise the suite.
#[derive(Default)]
struct Toy(Cell<u64>);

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

fn pad(scope: &Scope, nonce: &[u8], i: usize) -> u8 {
    fnv(&[scope.aad_label().as_bytes(), nonce, &i.to_be_bytes()]).to_be_bytes()[0] | 1
}

impl Keyring for Toy {
    fn id(&self) -> &str {
        "toy"
    }
    fn wrap(&self, scope: &Scope, key: &DataKey) -> Result<WrappedKey, SecretsError> {
        self.0.set(self.0.get() + 1);
        let nonce = self.0.get().to_be_bytes();
        let mut bytes = nonce.to_vec();
        bytes.extend(
            key.as_bytes()
                .iter()
                .enumerate()
                .map(|(i, b)| b ^ pad(scope, &nonce, i)),
        );
        let tag = fnv(&[scope.aad_label().as_bytes(), &bytes]);
        bytes.extend_from_slice(&tag.to_be_bytes());
        Ok(WrappedKey::new("toy", "1", bytes))
    }
    fn unwrap(&self, scope: &Scope, wrapped: &WrappedKey) -> Result<DataKey, SecretsError> {
        if wrapped.keyring() != "toy" || wrapped.key_id() != "1" {
            return Err(SecretsError::KeyMismatch);
        }
        let bytes = wrapped.bytes();
        if bytes.len() != 48 {
            return Err(SecretsError::Tampered);
        }
        let (body, tag) = bytes.split_at(40);
        if tag != fnv(&[scope.aad_label().as_bytes(), body]).to_be_bytes() {
            return Err(SecretsError::Tampered);
        }
        let (nonce, sealed) = body.split_at(8);
        let mut key = Zeroizing::new([0u8; 32]);
        for (i, b) in key.iter_mut().enumerate() {
            *b = sealed[i] ^ pad(scope, nonce, i);
        }
        Ok(DataKey::from_bytes(key))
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
    keyring_suite(|| Rc::new(Toy::default()));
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
        fn store_if(
            &self,
            s: &Scope,
            n: &SecretName,
            e: Option<&SealedRecord>,
            r: &SealedRecord,
        ) -> Result<(), SecretsError> {
            self.0.store_if(s, n, e, r)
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

#[test]
#[should_panic(expected = "keyring check `unknown_key_id_refused` failed")]
fn a_keyring_ignoring_key_ids_fails() {
    struct Lax(Toy);
    impl Keyring for Lax {
        fn id(&self) -> &str {
            self.0.id()
        }
        fn wrap(&self, s: &Scope, k: &DataKey) -> Result<WrappedKey, SecretsError> {
            self.0.wrap(s, k)
        }
        fn unwrap(&self, s: &Scope, w: &WrappedKey) -> Result<DataKey, SecretsError> {
            self.0
                .unwrap(s, &WrappedKey::new(w.keyring(), "1", w.bytes().to_vec()))
        }
        fn rewrap(&self, s: &Scope, w: &WrappedKey) -> Result<WrappedKey, SecretsError> {
            self.0.rewrap(s, w)
        }
        fn fingerprint(&self, s: &Scope, v: &[u8]) -> Result<String, SecretsError> {
            self.0.fingerprint(s, v)
        }
    }
    keyring_suite(|| Rc::new(Lax(Toy::default())));
}
