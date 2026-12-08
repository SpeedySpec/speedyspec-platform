//! The settings screens' ports are object-safe, their value is plain and their keys are the container's names.

use std::rc::Rc;

use speedyspec_wp_posts_contracts::{
    PAGE_CHOICES, POST_FORMATS, POST_WRITES, PageChoice, PageChoices, PostError, PostFormats,
};

struct Fake;

impl PageChoices for Fake {
    fn has_pages(&self) -> Result<bool, PostError> {
        Ok(true)
    }
    fn has_pages_with_status(&self, statuses: &[&str]) -> Result<bool, PostError> {
        Ok(statuses.contains(&"draft"))
    }
    fn dropdown(&self, statuses: &[&str]) -> Result<Vec<PageChoice>, PostError> {
        Ok(statuses
            .iter()
            .enumerate()
            .map(|(i, s)| PageChoice {
                value: i as u64,
                label: (*s).to_string(),
                depth: 0,
            })
            .collect())
    }
}

impl PostFormats for Fake {
    fn strings(&self) -> Vec<(String, String)> {
        vec![("standard".into(), "Standard".into())]
    }
}

#[test]
fn the_ports_are_object_safe() {
    let pages: Rc<dyn PageChoices> = Rc::new(Fake);
    assert!(pages.has_pages().unwrap());
    assert!(pages.has_pages_with_status(&["draft", "publish"]).unwrap());
    assert!(!pages.has_pages_with_status(&["publish"]).unwrap());
    let rows = pages.dropdown(&["publish"]).unwrap();
    assert_eq!(rows[0].clone(), rows[0]);
    let formats: Rc<dyn PostFormats> = Rc::new(Fake);
    assert_eq!(formats.strings()[0].0, "standard");
}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(PAGE_CHOICES, "SpeedySpec\\WpPosts\\PageChoices");
    assert_eq!(POST_FORMATS, "SpeedySpec\\WpPosts\\PostFormats");
    assert_eq!(POST_WRITES, "SpeedySpec\\WpPosts\\PostWrites");
}
