//! The sessions, auth cookies and sign-in contracts: their container keys, object safety, `SetCookie`'s redacted
//! `Debug`, and the default answers of the methods added to existing ports.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;
use speedyspec_wp_users_contracts::{
    APPLICATION_PASSWORD_LOOKUP, AUTH_COOKIE_CLEARER, AUTH_COOKIE_GENERATOR, AUTH_COOKIE_PARSER,
    AUTH_COOKIE_SETTER, AUTH_COOKIE_VALIDATOR, AUTH_REDIRECT, AUTHENTICATOR,
    ApplicationPasswordLookup, AuthCookieClearer, AuthCookieGenerator, AuthCookieParser,
    AuthCookieSetter, AuthCookieValidator, AuthRedirect, Authenticator, Constants, ErrorObjects,
    LOGOUT, Logout, Passwords, RESPONSE_COOKIES, Redirects, RequestValues, ResponseCookies,
    SESSION_MANAGER, SessionManager, SetCookie, Sites, Urls, UserError, UserId, UserProfiles,
};

#[test]
fn auth_keys_are_stable() {
    assert_eq!(
        AUTH_COOKIE_GENERATOR,
        "SpeedySpec\\WpUsers\\AuthCookieGenerator"
    );
    assert_eq!(AUTH_COOKIE_PARSER, "SpeedySpec\\WpUsers\\AuthCookieParser");
    assert_eq!(
        AUTH_COOKIE_VALIDATOR,
        "SpeedySpec\\WpUsers\\AuthCookieValidator"
    );
    assert_eq!(AUTH_COOKIE_SETTER, "SpeedySpec\\WpUsers\\AuthCookieSetter");
    assert_eq!(
        AUTH_COOKIE_CLEARER,
        "SpeedySpec\\WpUsers\\AuthCookieClearer"
    );
    assert_eq!(AUTHENTICATOR, "SpeedySpec\\WpUsers\\Authenticator");
    assert_eq!(LOGOUT, "SpeedySpec\\WpUsers\\Logout");
    assert_eq!(AUTH_REDIRECT, "SpeedySpec\\WpUsers\\AuthRedirect");
    assert_eq!(RESPONSE_COOKIES, "SpeedySpec\\WpUsers\\ResponseCookies");
    assert_eq!(
        APPLICATION_PASSWORD_LOOKUP,
        "SpeedySpec\\WpUsers\\ApplicationPasswordLookup"
    );
    assert_eq!(SESSION_MANAGER, "SpeedySpec\\WpUsers\\SessionManager");
}

fn cookie() -> SetCookie {
    SetCookie {
        name: b"wordpress_logged_in_abc".to_vec(),
        value: b"admin|1700000000|tokentokentoken|hmachmachmac".to_vec(),
        expires: 1_700_000_000,
        path: b"/".to_vec(),
        domain: b"example.org".to_vec(),
        secure: true,
        httponly: true,
    }
}

#[test]
fn set_cookie_debug_redacts() {
    let shown = format!(
        "{:?}",
        SetCookie {
            value: "secret".into(),
            ..cookie()
        }
    );
    assert!(!shown.contains("secret"), "{shown}");
    assert!(
        shown.contains("wordpress_logged_in_abc") && shown.contains("example.org"),
        "{shown}"
    );
    let shown = format!("{:?}", cookie());
    assert!(
        !shown.contains("tokentokentoken") && !shown.contains("hmachmachmac"),
        "{shown}"
    );
}

struct Stub;

impl AuthCookieGenerator for Stub {
    fn generate(
        &self,
        _user_id: &HookValue,
        _expiration: &HookValue,
        _scheme: &HookValue,
        _token: &HookValue,
    ) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
}

impl AuthCookieParser for Stub {
    fn parse(&self, _cookie: &HookValue, _scheme: &HookValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Bool(false))
    }
}

impl AuthCookieValidator for Stub {
    fn validate(&self, _cookie: &HookValue, _scheme: &HookValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Bool(false))
    }
}

impl AuthCookieSetter for Stub {
    fn set(
        &self,
        _user_id: &HookValue,
        _remember: &HookValue,
        _secure: &HookValue,
        _token: &HookValue,
    ) -> Result<(), UserError> {
        Ok(())
    }
}

impl AuthCookieClearer for Stub {
    fn clear(&self) -> Result<(), UserError> {
        Ok(())
    }
}

impl Authenticator for Stub {
    fn authenticate(
        &self,
        _username: &HookValue,
        _password: &HookValue,
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

impl Logout for Stub {
    fn logout(&self) -> Result<(), UserError> {
        Ok(())
    }
}

impl AuthRedirect for Stub {
    fn auth_redirect(&self) -> Result<(), UserError> {
        Ok(())
    }
}

impl ResponseCookies for Stub {
    fn set(&self, _cookie: &SetCookie) -> Result<(), UserError> {
        Ok(())
    }
}

impl ApplicationPasswordLookup for Stub {
    fn exists(&self, _user: UserId, _uuid: &str) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl SessionManager for Stub {
    fn get_sessions(&self, _user: UserId) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Array(Vec::new()))
    }

    fn get_session(&self, _user: UserId, _verifier: &str) -> Result<Option<PhpValue>, UserError> {
        Ok(None)
    }

    fn update_session(
        &self,
        _user: UserId,
        _verifier: &str,
        _session: Option<PhpValue>,
    ) -> Result<(), UserError> {
        Ok(())
    }

    fn destroy_other_sessions(&self, _user: UserId, _verifier: &str) -> Result<(), UserError> {
        Ok(())
    }

    fn destroy_all_sessions(&self, _user: UserId) -> Result<(), UserError> {
        Ok(())
    }

    fn drop_sessions(&self) -> Result<(), UserError> {
        Ok(())
    }
}

#[test]
fn traits_are_object_safe() {
    let _: Box<dyn AuthCookieGenerator> = Box::new(Stub);
    let _: Box<dyn AuthCookieParser> = Box::new(Stub);
    let _: Box<dyn AuthCookieValidator> = Box::new(Stub);
    let _: Box<dyn AuthCookieSetter> = Box::new(Stub);
    let _: Box<dyn AuthCookieClearer> = Box::new(Stub);
    let _: Box<dyn Authenticator> = Box::new(Stub);
    let _: Box<dyn Logout> = Box::new(Stub);
    let _: Box<dyn AuthRedirect> = Box::new(Stub);
    let _: Box<dyn ResponseCookies> = Box::new(Stub);
    let _: Box<dyn ApplicationPasswordLookup> = Box::new(Stub);
    let _: Box<dyn SessionManager> = Box::new(Stub);
}

/// Each existing port with only its required methods, so the new ones answer their defaults.
struct Minimal;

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

impl Passwords for Minimal {
    fn hash(&self, _password: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(b"$wp$2y$10$hash".to_vec()))
    }
    fn generate(&self, _length: i64, _special: bool) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
    fn rand(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Int(4))
    }
}

impl Redirects for Minimal {
    fn admin_url(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
    fn referer(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Bool(false))
    }
}

impl Urls for Minimal {
    fn home_url(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
    fn self_admin_url(&self, _path: &[u8]) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
    fn login_url(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
    fn nonce_url(&self, url: &PhpValue, _action: &[u8]) -> Result<PhpValue, UserError> {
        Ok(url.clone())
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

impl ErrorObjects for Minimal {
    fn new_error(&self) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
    fn add(
        &self,
        _error: &HookValue,
        _code: &str,
        _message: &PhpValue,
        _data: &PhpValue,
    ) -> Result<(), UserError> {
        Ok(())
    }
    fn has_errors(&self, _error: &HookValue) -> Result<bool, UserError> {
        Ok(false)
    }
    fn is_error(&self, _value: &HookValue) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl UserProfiles for Minimal {
    fn user_locale(&self, _user: UserId) -> Result<String, UserError> {
        Ok(String::new())
    }
    fn avatar_url(&self, _user: UserId) -> Result<String, UserError> {
        Ok(String::new())
    }
    fn user_setting(&self, _user: UserId, _name: &str) -> Result<Option<String>, UserError> {
        Ok(None)
    }
    fn set_user_setting(
        &self,
        _user: UserId,
        _name: &str,
        _value: Option<&str>,
    ) -> Result<bool, UserError> {
        Ok(false)
    }
}

impl Constants for Minimal {
    fn is_true(&self, _name: &str) -> Result<bool, UserError> {
        Ok(false)
    }
}

fn empty() -> PhpValue {
    PhpValue::Str(Vec::new())
}

#[test]
fn defaults_are_neutral() {
    // `$_SERVER` and `is_ssl()`.
    assert_eq!(
        RequestValues::server(&Minimal, "REQUEST_METHOD").unwrap(),
        None
    );
    assert!(!RequestValues::is_ssl(&Minimal).unwrap());

    // The password checks fail closed.
    let password = PhpValue::Str(b"password".to_vec());
    let hash = PhpValue::Str(b"$wp$2y$10$hash".to_vec());
    let user = PhpValue::Int(1);
    assert!(!Passwords::check(&Minimal, &password, &hash, &user).unwrap());
    assert!(!Passwords::needs_rehash(&Minimal, &hash, &user).unwrap());

    // Nothing redirects, so nothing stops.
    let location = PhpValue::Str(b"https://example.org/wp-login.php".to_vec());
    assert_eq!(Redirects::redirect(&Minimal, &location).unwrap(), None);
    assert_eq!(
        Redirects::set_url_scheme(&Minimal, &location, &PhpValue::Null).unwrap(),
        location
    );
    Redirects::nocache_headers(&Minimal).unwrap();
    assert!(!Redirects::force_ssl_admin(&Minimal).unwrap());

    // The sign-in URLs.
    assert_eq!(Urls::lostpassword_url(&Minimal).unwrap(), empty());
    assert_eq!(
        Urls::login_url_for(&Minimal, &location, true).unwrap(),
        empty()
    );

    // A single site: no network, not a subdomain install.
    assert_eq!(Sites::network(&Minimal).unwrap(), None);
    assert!(!Sites::is_subdomain_install(&Minimal).unwrap());

    // Nothing defined.
    assert!(!Constants::define(&Minimal, "COOKIEHASH", &empty()).unwrap());

    // The sign-in steps' outside calls: an error with no code, nobody spammy, not in an admin screen, no option.
    assert_eq!(
        ErrorObjects::error_code(&Minimal, &HookValue::Null).unwrap(),
        empty()
    );
    assert!(!Sites::is_user_spammy(&Minimal, &HookValue::Null).unwrap());
    assert!(!RequestValues::is_blog_admin(&Minimal).unwrap());
    assert!(!RequestValues::is_network_admin(&Minimal).unwrap());
    assert_eq!(
        UserProfiles::user_option(&Minimal, "use_ssl", &PhpValue::Int(1)).unwrap(),
        PhpValue::Bool(false)
    );
}
