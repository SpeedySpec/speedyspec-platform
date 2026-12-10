//! The cookies a response sets: PHP's `setcookie()`, which `wp_set_auth_cookie()` and `wp_clear_auth_cookie()` call
//! (pluggable.php L1077-L1253, WordPress 7.2-RC2).

use std::fmt;

use crate::UserError;

/// One `setcookie( $name, $value, $expires, $path, $domain, $secure, $httponly )` call, its seven arguments in order.
///
/// Bytes, as PHP's strings are. `Debug` redacts `value`: an auth cookie's value carries a session token and an HMAC.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct SetCookie {
    /// `$name`.
    pub name: Vec<u8>,
    /// `$value`.
    pub value: Vec<u8>,
    /// `$expires`, a Unix timestamp; `0` for a session cookie.
    pub expires: i64,
    /// `$path`.
    pub path: Vec<u8>,
    /// `$domain`.
    pub domain: Vec<u8>,
    /// `$secure`.
    pub secure: bool,
    /// `$httponly`.
    pub httponly: bool,
}

impl fmt::Debug for SetCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetCookie")
            .field("name", &String::from_utf8_lossy(&self.name))
            .field("value", &"<redacted>")
            .field("expires", &self.expires)
            .field("path", &String::from_utf8_lossy(&self.path))
            .field("domain", &String::from_utf8_lossy(&self.domain))
            .field("secure", &self.secure)
            .field("httponly", &self.httponly)
            .finish()
    }
}

/// Where a response's cookies go.
///
/// The default adapter calls PHP's own `setcookie()` with the seven arguments, so the `Set-Cookie` header is PHP's
/// byte for byte; a capturing adapter keeps the lines instead of sending them. There is no neutral answer: a worker
/// always has `setcookie()`.
pub trait ResponseCookies {
    /// `setcookie()` with `cookie`'s seven arguments.
    fn set(&self, cookie: &SetCookie) -> Result<(), UserError>;
}
