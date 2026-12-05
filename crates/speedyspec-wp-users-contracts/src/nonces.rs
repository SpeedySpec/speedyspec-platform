//! WordPress's nonces for the current user, the referer checks, and the ports they reach unported code through
//! (pluggable.php, WordPress 7.2-RC2).

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::UserError;

/// `wp_create_nonce()` and `wp_verify_nonce()`, for the current user and session.
pub trait Nonces {
    /// `wp_create_nonce( $action )`.
    fn create(&self, action: &str) -> String;
    /// `wp_verify_nonce( $nonce, $action )`: `Some(1)` when it was made in the current tick, `Some(2)` in the one
    /// before, `None` when it is not valid.
    fn verify(&self, nonce: &str, action: &str) -> Option<u8>;
}

/// `wp_nonce_tick( $action )` (pluggable.php L2438-L2465) as a port PHP may rebind. The neutral answer, when PHP binds
/// nothing, is that the Rust nonces compute it.
pub trait NonceTick {
    /// What `wp_nonce_tick()` returns, as the caller passed `action`.
    fn wp_nonce_tick(&self, action: &HookValue) -> Result<HookValue, UserError>;
}

/// `wp_create_nonce( $action )` (pluggable.php L2533-L2559) as a port PHP may rebind. The neutral answer, when PHP
/// binds nothing, is that the Rust [`Nonces`] create it.
pub trait NonceCreator {
    /// What `wp_create_nonce()` returns, as the caller passed `action`.
    fn wp_create_nonce(&self, action: &HookValue) -> Result<HookValue, UserError>;
}

/// `wp_verify_nonce( $nonce, $action )` (pluggable.php L2467-L2531) as a port PHP may rebind. The neutral answer, when
/// PHP binds nothing, is that the Rust [`Nonces`] verify it.
pub trait NonceVerifier {
    /// What `wp_verify_nonce()` returns (`1`, `2` or `false`), as the caller passed the arguments.
    fn wp_verify_nonce(
        &self,
        nonce: &HookValue,
        action: &HookValue,
    ) -> Result<HookValue, UserError>;
}

/// `check_admin_referer( $action, $query_arg )` (pluggable.php L1359-L1407) as a port PHP may rebind. The neutral
/// answer, when PHP binds nothing, is that the Rust checks run.
pub trait AdminRefererCheck {
    /// What `check_admin_referer()` returns (`1`, `2` or `false`), as the caller passed the arguments.
    fn check_admin_referer(
        &self,
        action: &HookValue,
        query_arg: &HookValue,
    ) -> Result<HookValue, UserError>;
}

/// `check_ajax_referer( $action, $query_arg, $stop )` (pluggable.php L1409-L1465) as a port PHP may rebind. The
/// neutral answer, when PHP binds nothing, is that the Rust checks run.
pub trait AjaxRefererCheck {
    /// What `check_ajax_referer()` returns (`1`, `2` or `false`), as the caller passed the arguments.
    fn check_ajax_referer(
        &self,
        action: &HookValue,
        query_arg: &HookValue,
        stop: &HookValue,
    ) -> Result<HookValue, UserError>;
}

/// `wp_get_session_token()` (user.php L3721-L3724), which the nonces read from the `logged_in` cookie. Its PHP
/// target is unported code.
pub trait SessionTokenSource {
    /// The session token, or `''` for none. The neutral answer, when PHP binds nothing, is `''`.
    fn token(&self) -> Result<PhpValue, UserError>;
}

/// PHP's `hash_hmac()` and `hash_hmac_algos()`, which `wp_hash()` and `wp_salt()` call (pluggable.php L2561-L2747).
pub trait HashHmac {
    /// `hash_hmac_algos()`. The neutral answer, when PHP binds nothing, is `md5`, `sha1` and `sha256`.
    fn algos(&self) -> Result<Vec<Vec<u8>>, UserError>;
    /// `hash_hmac( $algo, $data, $key )`. There is no neutral answer: a worker always has it.
    fn hmac(&self, algo: &[u8], data: &PhpValue, key: &PhpValue) -> Result<PhpValue, UserError>;
}

/// `admin_url()` (link-template.php L3606-L3608) and `wp_get_referer()` (functions.php L2014-L2029), which
/// `check_admin_referer()` compares (pluggable.php L1385-L1386). Phase 7 adds the methods `auth_redirect()` needs.
pub trait Redirects {
    /// `admin_url()`. The neutral answer, when PHP binds nothing, is `''`.
    fn admin_url(&self) -> Result<PhpValue, UserError>;
    /// `wp_get_referer()`. The neutral answer, when PHP binds nothing, is `false`.
    fn referer(&self) -> Result<PhpValue, UserError>;
}

/// How a failed check ends the request: `wp_nonce_ays()` (functions.php L3810-L3848), `wp_die()` (functions.php
/// L3905-L3976), PHP's `die` and `wp_doing_ajax()` (load.php L1785-L1794), as `check_admin_referer()` and
/// `check_ajax_referer()` call them (pluggable.php L1401-L1459).
///
/// The neutral answer, when PHP binds nothing: `die` always works, `wp_die` and `nonce_ays` fall back to `die`, and
/// `doing_ajax` to `false`.
pub trait Die {
    /// `wp_nonce_ays( $action )`, which ends the request.
    fn nonce_ays(&self, action: &HookValue) -> Result<(), UserError>;
    /// `wp_die( $message, '', $status )`, with the status as the response code, which ends the request.
    fn wp_die(&self, message: &PhpValue, status: i64) -> Result<(), UserError>;
    /// `die( $status )`, which ends the request with the PHP value as its exit status or message.
    fn die(&self, status: &PhpValue) -> Result<(), UserError>;
    /// `wp_doing_ajax()`.
    fn doing_ajax(&self) -> Result<bool, UserError>;
}
