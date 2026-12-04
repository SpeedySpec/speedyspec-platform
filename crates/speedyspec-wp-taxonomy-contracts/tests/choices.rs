//! The term-choices port is object-safe, its value is plain and its key is the container's name.

use std::rc::Rc;

use speedyspec_wp_taxonomy_contracts::{TERM_CHOICES, TaxonomyError, TermChoice, TermChoices};

struct Fake;

impl TermChoices for Fake {
    fn dropdown(&self, taxonomy: &str) -> Result<Vec<TermChoice>, TaxonomyError> {
        Ok(vec![TermChoice {
            value: 1,
            label: taxonomy.to_string(),
            depth: 0,
        }])
    }
}

#[test]
fn the_port_is_object_safe() {
    let choices: Rc<dyn TermChoices> = Rc::new(Fake);
    let rows = choices.dropdown("category").unwrap();
    assert_eq!(rows[0].label, "category");
    assert_eq!(rows[0].clone(), rows[0]);
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(TERM_CHOICES, "SpeedySpec\\WpTaxonomy\\TermChoices");
}
