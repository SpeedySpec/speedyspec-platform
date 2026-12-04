//! The avatars port is object-safe and its key is the container's name.

use std::rc::Rc;

use speedyspec_wp_users_contracts::{AVATARS, Avatars};

struct Fake;

impl Avatars for Fake {
    fn avatar_url(&self, email: &str, size: u32, default: &str, force_default: bool) -> String {
        format!("https://avatar.test/{email}/{size}/{default}/{force_default}")
    }
    fn avatar_html(&self, email: &str, size: u32, default: &str, force_default: bool) -> String {
        format!(
            "<img src=\"{}\">",
            self.avatar_url(email, size, default, force_default)
        )
    }
}

#[test]
fn the_port_is_object_safe() {
    let avatars: Rc<dyn Avatars> = Rc::new(Fake);
    assert_eq!(
        avatars.avatar_url("a@b.test", 32, "mystery", false),
        "https://avatar.test/a@b.test/32/mystery/false"
    );
    assert!(
        avatars
            .avatar_html("a@b.test", 32, "mystery", true)
            .starts_with("<img")
    );
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(AVATARS, "SpeedySpec\\WpUsers\\Avatars");
}
