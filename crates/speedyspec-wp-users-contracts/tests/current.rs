//! The current user's contracts: the keys name their traits, the four traits are object safe, and phase 2's
//! implementors still compile.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;
use speedyspec_wp_users_contracts::{
    CURRENT_USER, CURRENT_USER_GETTER, CURRENT_USER_SETTER, Capabilities, CurrentUser,
    CurrentUserGetter, CurrentUserSetter, IDENTITY, LOGGED_IN_CHECK, LoggedInCheck, UserError,
    UserLookup,
};

#[test]
fn keys_name_their_traits() {
    let prefix = "SpeedySpec\\WpUsers\\";
    assert_eq!(CURRENT_USER, format!("{prefix}CurrentUser"));
    assert_eq!(CURRENT_USER_SETTER, format!("{prefix}CurrentUserSetter"));
    assert_eq!(CURRENT_USER_GETTER, format!("{prefix}CurrentUserGetter"));
    assert_eq!(LOGGED_IN_CHECK, format!("{prefix}LoggedInCheck"));
    assert!(IDENTITY.starts_with(prefix));
    assert!(IDENTITY.ends_with("Identity"));
}

struct Nobody;

impl CurrentUser for Nobody {
    fn current(&self) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
    fn id(&self) -> Result<i64, UserError> {
        Ok(0)
    }
    fn logged_in(&self) -> Result<bool, UserError> {
        Ok(false)
    }
    fn set(&self, _: &HookValue, _: &HookValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
    fn can(&self, _: &PhpValue, _: &[HookValue]) -> Result<bool, UserError> {
        Ok(false)
    }
    fn can_for_site(
        &self,
        _: &HookValue,
        _: &PhpValue,
        _: &[HookValue],
    ) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl CurrentUserSetter for Nobody {
    fn wp_set_current_user(&self, _: &HookValue, _: &HookValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl CurrentUserGetter for Nobody {
    fn wp_get_current_user(&self) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl LoggedInCheck for Nobody {
    fn is_user_logged_in(&self) -> Result<bool, UserError> {
        Ok(false)
    }
}

#[test]
fn traits_are_object_safe() {
    let current: Box<dyn CurrentUser> = Box::new(Nobody);
    let setter: Box<dyn CurrentUserSetter> = Box::new(Nobody);
    let getter: Box<dyn CurrentUserGetter> = Box::new(Nobody);
    let logged_in: Box<dyn LoggedInCheck> = Box::new(Nobody);
    assert_eq!(current.id().unwrap(), 0);
    assert!(!current.logged_in().unwrap());
    assert!(
        setter
            .wp_set_current_user(&HookValue::Int(0), &HookValue::Str(String::new()))
            .is_ok()
    );
    assert!(getter.wp_get_current_user().is_ok());
    assert!(!logged_in.is_user_logged_in().unwrap());
}

struct PhaseTwo;

impl UserLookup for PhaseTwo {
    fn user_login(&self, _: &PhpValue) -> Result<Option<Vec<u8>>, UserError> {
        Ok(None)
    }
    fn has_cap(&self, _: &PhpValue, _: &[u8]) -> Result<bool, UserError> {
        Ok(false)
    }
    fn user_can(&self, _: &PhpValue, _: &[u8]) -> Result<bool, UserError> {
        Ok(false)
    }
    fn current_user_id(&self) -> Result<i64, UserError> {
        Ok(0)
    }
    fn current_user(&self) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl Capabilities for PhaseTwo {
    fn map_meta_cap(
        &self,
        _: &PhpValue,
        _: &PhpValue,
        _: &[HookValue],
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Array(Vec::new()))
    }
    fn is_super_admin(&self, _: &PhpValue) -> Result<bool, UserError> {
        Ok(false)
    }
    fn user_can(&self, _: &HookValue, _: &PhpValue, _: &[HookValue]) -> Result<bool, UserError> {
        Ok(false)
    }
    fn author_can(&self, _: &HookValue, _: &PhpValue, _: &[HookValue]) -> Result<bool, UserError> {
        Ok(false)
    }
    fn user_can_for_site(
        &self,
        _: &HookValue,
        _: &PhpValue,
        _: &PhpValue,
        _: &[HookValue],
    ) -> Result<bool, UserError> {
        Ok(false)
    }
}

#[test]
fn phase_two_impls_still_compile() {
    let lookup: Box<dyn UserLookup> = Box::new(PhaseTwo);
    let caps: Box<dyn Capabilities> = Box::new(PhaseTwo);
    assert_eq!(lookup.current_user_id().unwrap(), 0);
    assert!(!caps.is_super_admin(&PhpValue::Int(0)).unwrap());
}
