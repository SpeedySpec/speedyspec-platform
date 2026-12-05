//! The ports are object-safe and keyed, and the kind is the upgrader's.

use speedyspec_php_serialize::PhpValue;

use speedyspec_wp_updates_contracts::{
    AUTO_UPDATES, AutoUpdates, ExtensionKind, UPDATE_CHECKS, UpdateChecks, UpdateCounts, keys,
};

struct Fake;

impl UpdateChecks for Fake {
    fn check_plugins(&self) {}
    fn check_themes(&self) {}
    fn plugin_updates(&self) -> Option<PhpValue> {
        Some(PhpValue::Null)
    }
    fn theme_updates(&self) -> Option<PhpValue> {
        None
    }
    fn forget_plugin_updates(&self) {}
    fn counts(&self) -> UpdateCounts {
        UpdateCounts {
            plugins: 2,
            themes: 1,
            wordpress: 0,
            translations: 1,
            total: 4,
        }
    }
}

impl AutoUpdates for Fake {
    fn enabled_for(&self, kind: ExtensionKind) -> bool {
        kind == ExtensionKind::Plugin
    }
    fn message(&self, kind: ExtensionKind) -> String {
        format!("{kind:?}")
    }
}

#[test]
fn ports_are_object_safe_and_keyed() {
    let checks: Box<dyn UpdateChecks> = Box::new(Fake);
    checks.check_plugins();
    checks.check_themes();
    checks.forget_plugin_updates();
    assert!(checks.plugin_updates().is_some());
    assert!(checks.theme_updates().is_none());
    let counts = checks.counts();
    assert_eq!(
        counts.plugins + counts.themes + counts.wordpress + counts.translations,
        counts.total
    );

    let auto: Box<dyn AutoUpdates> = Box::new(Fake);
    assert!(auto.enabled_for(ExtensionKind::Plugin));
    assert!(!auto.enabled_for(ExtensionKind::Theme));
    assert_eq!(auto.message(ExtensionKind::Theme), "Theme");

    assert_eq!(UPDATE_CHECKS, "SpeedySpec\\WpUpdates\\UpdateChecks");
    assert_eq!(AUTO_UPDATES, "SpeedySpec\\WpUpdates\\AutoUpdates");
    assert_eq!(keys::UPDATE_CHECKS, UPDATE_CHECKS);
    assert_eq!(keys::AUTO_UPDATES, AUTO_UPDATES);
}

#[test]
fn the_kind_is_the_upgraders() {
    let kind: speedyspec_wp_upgrader_contracts::ExtensionKind = ExtensionKind::Theme;
    assert_eq!(kind, ExtensionKind::Theme);
}
