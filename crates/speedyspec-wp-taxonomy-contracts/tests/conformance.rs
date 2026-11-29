//! The conformance suite passes over the simplest source, a list. Run with `--features conformance`.
#![cfg(feature = "conformance")]

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_taxonomy_contracts::conformance::taxonomies_suite;
use speedyspec_wp_taxonomy_contracts::{FieldRow, Taxonomies, TaxonomyError, TaxonomyObject};

struct List(Vec<TaxonomyObject>);

impl Taxonomies for List {
    fn taxonomy(&self, name: &[u8]) -> Result<Option<TaxonomyObject>, TaxonomyError> {
        Ok(self.0.iter().find(|t| t.name.as_bytes() == name).cloned())
    }

    fn taxonomies(&self) -> Result<Vec<TaxonomyObject>, TaxonomyError> {
        Ok(self.0.clone())
    }

    fn exists(&self, name: &[u8]) -> Result<bool, TaxonomyError> {
        Ok(self.0.iter().any(|t| t.name.as_bytes() == name))
    }

    fn field(&self, name: &[u8], field: &str) -> Result<Option<PhpValue>, TaxonomyError> {
        Ok(self
            .0
            .iter()
            .find(|t| t.name.as_bytes() == name)
            .and_then(|t| t.state.get(field.as_bytes()))
            .filter(|v| **v != PhpValue::Null)
            .cloned())
    }

    fn fields(&self, fields: &[&str]) -> Result<Vec<FieldRow>, TaxonomyError> {
        Ok(self
            .0
            .iter()
            .map(|t| {
                let values = fields
                    .iter()
                    .map(|f| {
                        t.state
                            .get(f.as_bytes())
                            .filter(|v| **v != PhpValue::Null)
                            .cloned()
                    })
                    .collect();
                (t.name.clone(), values)
            })
            .collect())
    }
}

#[test]
fn a_list_conforms() {
    taxonomies_suite(&|seed| Box::new(List(seed)));
}
