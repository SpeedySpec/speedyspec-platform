//! The keys, nonces and referer-check contracts: their container keys, object safety, and the default answers of
//! the methods added to existing ports.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;
use speedyspec_wp_users_contracts::{
    ADMIN_REFERER_CHECK, AJAX_REFERER_CHECK, AdminRefererCheck, AjaxRefererCheck, Constants, DIE,
    Die, HASH_HMAC, HashHmac, KEYED_HASHER, KEYS, KeyedHasher, Keys, NONCE_CREATOR, NONCE_TICK,
    NONCE_VERIFIER, NonceCreator, NonceTick, NonceVerifier, REDIRECTS, Redacted, Redirects,
    RequestValues, SALT_SOURCE, SESSION_TOKEN_SOURCE, SaltSource, SessionTokenSource, Sites,
    UserError,
};

#[test]
fn keys_name_their_traits() {
    for (key, name) in [
        (KEYS, "Keys"),
        (SALT_SOURCE, "SaltSource"),
        (KEYED_HASHER, "KeyedHasher"),
        (NONCE_TICK, "NonceTick"),
        (NONCE_CREATOR, "NonceCreator"),
        (NONCE_VERIFIER, "NonceVerifier"),
        (ADMIN_REFERER_CHECK, "AdminRefererCheck"),
        (AJAX_REFERER_CHECK, "AjaxRefererCheck"),
        (SESSION_TOKEN_SOURCE, "SessionTokenSource"),
        (HASH_HMAC, "HashHmac"),
        (REDIRECTS, "Redirects"),
        (DIE, "Die"),
    ] {
        assert_eq!(key, format!("SpeedySpec\\WpUsers\\{name}"));
    }
}

struct Stub;

impl Keys for Stub {
    fn salt(&self, _scheme: &str) -> Result<Redacted, UserError> {
        Ok(Redacted::new("salt"))
    }
    fn hash(&self, _data: &[u8], _scheme: &str, _algo: &str) -> Result<String, UserError> {
        Ok(String::new())
    }
    fn available(&self) -> Result<bool, UserError> {
        Ok(true)
    }
}

impl SaltSource for Stub {
    fn wp_salt(&self, _scheme: &HookValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl KeyedHasher for Stub {
    fn wp_hash(
        &self,
        _data: &HookValue,
        _scheme: &HookValue,
        _algo: &HookValue,
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl NonceTick for Stub {
    fn wp_nonce_tick(&self, _action: &HookValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl NonceCreator for Stub {
    fn wp_create_nonce(&self, _action: &HookValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl NonceVerifier for Stub {
    fn wp_verify_nonce(
        &self,
        _nonce: &HookValue,
        _action: &HookValue,
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl AdminRefererCheck for Stub {
    fn check_admin_referer(
        &self,
        _action: &HookValue,
        _query_arg: &HookValue,
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl AjaxRefererCheck for Stub {
    fn check_ajax_referer(
        &self,
        _action: &HookValue,
        _query_arg: &HookValue,
        _stop: &HookValue,
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl SessionTokenSource for Stub {
    fn token(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
}

impl HashHmac for Stub {
    fn algos(&self) -> Result<Vec<Vec<u8>>, UserError> {
        Ok(Vec::new())
    }
    fn hmac(&self, _algo: &[u8], _data: &PhpValue, _key: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Bool(false))
    }
}

impl Redirects for Stub {
    fn admin_url(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
    fn referer(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Bool(false))
    }
}

impl Die for Stub {
    fn nonce_ays(&self, _action: &HookValue) -> Result<(), UserError> {
        Ok(())
    }
    fn wp_die(&self, _message: &PhpValue, _status: i64) -> Result<(), UserError> {
        Ok(())
    }
    fn die(&self, _status: &PhpValue) -> Result<(), UserError> {
        Ok(())
    }
    fn doing_ajax(&self) -> Result<bool, UserError> {
        Ok(false)
    }
}

#[test]
fn traits_are_object_safe() {
    let _: Box<dyn Keys> = Box::new(Stub);
    let _: Box<dyn SaltSource> = Box::new(Stub);
    let _: Box<dyn KeyedHasher> = Box::new(Stub);
    let _: Box<dyn NonceTick> = Box::new(Stub);
    let _: Box<dyn NonceCreator> = Box::new(Stub);
    let _: Box<dyn NonceVerifier> = Box::new(Stub);
    let _: Box<dyn AdminRefererCheck> = Box::new(Stub);
    let _: Box<dyn AjaxRefererCheck> = Box::new(Stub);
    let _: Box<dyn SessionTokenSource> = Box::new(Stub);
    let _: Box<dyn HashHmac> = Box::new(Stub);
    let _: Box<dyn Redirects> = Box::new(Stub);
    let _: Box<dyn Die> = Box::new(Stub);
}

struct Minimal;

impl Constants for Minimal {
    fn is_true(&self, _name: &str) -> Result<bool, UserError> {
        Ok(true)
    }
}

impl Sites for Minimal {
    fn is_multisite(&self) -> Result<bool, UserError> {
        Ok(false)
    }
    fn current_blog_id(&self) -> Result<u64, UserError> {
        Ok(1)
    }
    fn blog_prefix(&self, _site: u64) -> Result<Vec<u8>, UserError> {
        Ok(b"wp_".to_vec())
    }
    fn blog_option(
        &self,
        _site: u64,
        _name: &[u8],
        default: &PhpValue,
    ) -> Result<PhpValue, UserError> {
        Ok(default.clone())
    }
    fn update_blog_option(
        &self,
        _site: u64,
        _name: &[u8],
        _value: &PhpValue,
    ) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl RequestValues for Minimal {
    fn post(&self, _key: &str) -> Result<Option<PhpValue>, UserError> {
        Ok(None)
    }
    fn set_post(&self, _key: &str, _value: &PhpValue) -> Result<(), UserError> {
        Ok(())
    }
    fn cookie(&self, _key: &str) -> Result<Option<PhpValue>, UserError> {
        Ok(None)
    }
    fn global(&self, _name: &str) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
    fn set_global(&self, _name: &str, _value: &HookValue) -> Result<(), UserError> {
        Ok(())
    }
}

#[test]
fn defaults_answer_neutral() {
    assert_eq!(Constants::value(&Minimal, "AUTH_KEY").unwrap(), None);
    assert_eq!(Sites::current_network_id(&Minimal).unwrap(), 1);
    assert_eq!(RequestValues::request(&Minimal, "_wpnonce").unwrap(), None);
}
