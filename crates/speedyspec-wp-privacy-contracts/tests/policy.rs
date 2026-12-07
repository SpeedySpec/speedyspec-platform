//! The privacy policy port is object-safe and keyed in the container's names.

use speedyspec_wp_privacy_contracts::{PRIVACY_POLICY, PrivacyPolicy};

struct Fake;

impl PrivacyPolicy for Fake {
    fn default_content(&self) -> String {
        "<h2>Who we are</h2>".into()
    }
}

#[test]
fn privacy_policy_is_object_safe() {
    let port: Box<dyn PrivacyPolicy> = Box::new(Fake);
    assert_eq!(port.default_content(), "<h2>Who we are</h2>");
}

#[test]
fn privacy_policy_key() {
    assert_eq!(PRIVACY_POLICY, "SpeedySpec\\WpPrivacy\\PrivacyPolicy");
}
