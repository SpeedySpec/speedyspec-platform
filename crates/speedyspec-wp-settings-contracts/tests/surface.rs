//! The ports are object-safe, the keys are distinct and the error is a plain value.

use std::rc::Rc;

use speedyspec_wp_settings_contracts::{
    AllowedOptions, OptionRows, SettingsError, SettingsErrors, SettingsSections, keys,
};

fn assert_value<T: Clone + PartialEq + Eq + std::fmt::Debug>() {}

#[test]
fn every_port_is_object_safe() {
    fn _a(_: Rc<dyn AllowedOptions>) {}
    fn _e(_: Rc<dyn SettingsErrors>) {}
    fn _s(_: Rc<dyn SettingsSections>) {}
    fn _o(_: Rc<dyn OptionRows>) {}
}

#[test]
fn keys_are_distinct_and_namespaced() {
    let all = [
        keys::ALLOWED_OPTIONS,
        keys::SETTINGS_ERRORS,
        keys::SETTINGS_SECTIONS,
        keys::OPTION_ROWS,
    ];
    for (i, a) in all.iter().enumerate() {
        assert!(a.starts_with("SpeedySpec\\Settings\\"));
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn settings_error_is_a_plain_value() {
    assert_value::<SettingsError>();
}
