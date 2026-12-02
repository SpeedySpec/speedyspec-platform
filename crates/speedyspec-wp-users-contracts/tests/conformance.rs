//! The role store suite over a map-backed store, so the suite itself is checked. Run with `--features conformance`.
#![cfg(feature = "conformance")]

use std::cell::RefCell;
use std::collections::HashMap;

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_users_contracts::conformance::role_store_suite;
use speedyspec_wp_users_contracts::{RoleStore, SiteId, UserError};

#[derive(Default)]
struct MapStore(RefCell<HashMap<(u64, Vec<u8>), PhpValue>>);

impl RoleStore for MapStore {
    fn load(&self, site: SiteId, key: &[u8]) -> Result<PhpValue, UserError> {
        Ok(self
            .0
            .borrow()
            .get(&(site.0, key.to_vec()))
            .cloned()
            .unwrap_or(PhpValue::Array(vec![])))
    }

    fn save(
        &self,
        site: SiteId,
        key: &[u8],
        roles: &PhpValue,
        _: Option<bool>,
    ) -> Result<(), UserError> {
        self.0
            .borrow_mut()
            .insert((site.0, key.to_vec()), roles.clone());
        Ok(())
    }
}

#[test]
fn map_store_passes() {
    role_store_suite(&|| Box::new(MapStore::default()));
}
