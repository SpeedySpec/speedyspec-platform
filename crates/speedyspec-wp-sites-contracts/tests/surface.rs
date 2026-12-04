//! The sites port is object-safe, its value is a plain value and its key is the container's name.

use std::cell::RefCell;

use speedyspec_wp_sites_contracts::{MySites, UserSite, keys};
use speedyspec_wp_users_contracts::UserId;

fn site(id: u64) -> UserSite {
    UserSite {
        id,
        name: format!("Site {id}"),
    }
}

#[derive(Default)]
struct Fake {
    stack: RefCell<Vec<u64>>,
}

impl MySites for Fake {
    fn blogs_of_user(&self, user: UserId) -> Vec<UserSite> {
        if user == UserId(1) {
            vec![site(1), site(2)]
        } else {
            Vec::new()
        }
    }
    fn site(&self, id: u64) -> Option<UserSite> {
        (id <= 2).then(|| site(id))
    }
    fn home_url(&self, id: u64) -> String {
        format!("https://example.test/{id}/")
    }
    fn rest_url(&self, id: u64) -> String {
        format!("https://example.test/{id}/wp-json/")
    }
    fn switch_to(&self, id: u64) {
        self.stack.borrow_mut().push(id);
    }
    fn restore(&self) {
        self.stack.borrow_mut().pop();
    }
}

#[test]
fn the_port_is_object_safe() {
    let sites: Box<dyn MySites> = Box::new(Fake::default());
    assert_eq!(sites.blogs_of_user(UserId(1)), [site(1), site(2)]);
    assert!(sites.blogs_of_user(UserId(9)).is_empty());
    assert_eq!(sites.site(2), Some(site(2)));
    assert_eq!(sites.site(3), None);
    assert_eq!(sites.home_url(2), "https://example.test/2/");
    assert_eq!(sites.rest_url(2), "https://example.test/2/wp-json/");
    sites.switch_to(2);
    sites.restore();
}

#[test]
fn the_value_is_clone_debug_and_equal() {
    let a = site(7);
    assert_eq!(a.clone(), a);
    assert!(format!("{a:?}").contains("Site 7"));
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(keys::MY_SITES, "SpeedySpec\\WpSites\\MySites");
}

#[test]
fn network_name_defaults_to_none() {
    // `Fake` does not override it, so the provided body answers.
    let sites: Box<dyn MySites> = Box::new(Fake::default());
    assert_eq!(sites.network_name(), None);
}
