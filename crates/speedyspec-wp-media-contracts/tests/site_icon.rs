//! The site icon port is object-safe and its key is the container's name.

use std::rc::Rc;

use speedyspec_wp_media_contracts::{SITE_ICONS, SiteIcons};

struct Fake;

impl SiteIcons for Fake {
    fn icon_url(&self, size: u32) -> Option<String> {
        (size > 0).then(|| format!("https://example.test/icon-{size}.png"))
    }
    fn alt(&self, attachment: u64) -> String {
        format!("alt {attachment}")
    }
}

#[test]
fn the_port_is_object_safe() {
    let icons: Rc<dyn SiteIcons> = Rc::new(Fake);
    assert_eq!(
        icons.icon_url(512).as_deref(),
        Some("https://example.test/icon-512.png")
    );
    assert_eq!(icons.icon_url(0), None);
    assert_eq!(icons.alt(3), "alt 3");
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(SITE_ICONS, "SpeedySpec\\WpMedia\\SiteIcons");
}
