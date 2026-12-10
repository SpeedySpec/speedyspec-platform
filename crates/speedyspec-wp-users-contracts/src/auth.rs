//! Signing in and out, WordPress sessions, and the admin shell's JWT session tokens (pluggable.php, user.php and
//! class-wp-session-tokens.php, WordPress 7.2-RC2).
//!
//! The values holding secrets write their `Debug` by hand: a password, a session verifier and a `Set-Cookie` line
//! never reach a log.

use std::fmt;

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{UserError, UserId};

const REDACTED: &str = "<redacted>";

/// What `wp_signon()` is given.
///
/// `Debug` redacts `password`.
#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    /// `user_login`: a login or an email address.
    pub login: String,
    /// `user_password`.
    pub password: String,
    /// `remember`.
    pub remember: bool,
    /// `$secure_cookie`.
    pub secure: bool,
    /// `false`: `send_auth_cookies` is filtered to `false` for the call, so WordPress sends no cookie.
    pub cookies: bool,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("login", &self.login)
            .field("password", &REDACTED)
            .field("remember", &self.remember)
            .field("secure", &self.secure)
            .field("cookies", &self.cookies)
            .finish()
    }
}

/// A WordPress session (`WP_Session_Tokens`).
///
/// The verifier is the session's key in the `session_tokens` user meta: the SHA-256 of the raw token, which the
/// adapter reads from the `set_logged_in_cookie` action's `$token`. The raw token never leaves the adapter.
///
/// `Debug` redacts `verifier`.
#[derive(Clone, PartialEq, Eq)]
pub struct WpSession {
    /// The session's verifier.
    pub verifier: String,
    /// When the session expires, a Unix timestamp.
    pub expiration: i64,
}

impl fmt::Debug for WpSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WpSession")
            .field("verifier", &REDACTED)
            .field("expiration", &self.expiration)
            .finish()
    }
}

/// A user who signed in, and their session.
///
/// `Debug` redacts `set_cookies` (and, through [`WpSession`], the verifier).
#[derive(Clone, PartialEq, Eq)]
pub struct SignedIn {
    /// The user.
    pub user: UserId,
    /// Their new session.
    pub session: WpSession,
    /// The `Set-Cookie` lines WordPress sent; empty when it sent none.
    pub set_cookies: Vec<String>,
}

impl fmt::Debug for SignedIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignedIn")
            .field("user", &self.user)
            .field("session", &self.session)
            .field(
                "set_cookies",
                &format_args!("[{REDACTED}; {}]", self.set_cookies.len()),
            )
            .finish()
    }
}

/// Why `wp_signon()` failed: its `WP_Error`'s code and message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthFailure {
    /// The error code (`invalid_username`, `incorrect_password`, ...).
    pub code: String,
    /// The error message, as WordPress gives it.
    pub message: String,
}

impl fmt::Display for AuthFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for AuthFailure {}

/// Signing in and out, and WordPress's sessions.
pub trait Authentication {
    /// `wp_signon()`. `set_cookies` is empty when `credentials.cookies` is `false`.
    fn sign_on(&self, credentials: &Credentials) -> Result<SignedIn, AuthFailure>;

    /// The request was authenticated by WordPress's own application-password check (`Authorization: Basic`):
    /// creates a WordPress session for `user`, expiring as `auth_cookie_expiration` gives with `remember` false,
    /// whose session data carries `ss_application_password => uuid`. No cookies.
    fn application_password_session(
        &self,
        user: UserId,
        uuid: &str,
    ) -> Result<SignedIn, AuthFailure>;

    /// The session exists in `session_tokens`, has not expired, and, when its data names an application password,
    /// that password still exists (`WP_Application_Passwords::get_user_application_password()`).
    fn session_active(&self, user: UserId, verifier: &str) -> Result<bool, UserError>;

    /// Destroys the session with this verifier (`WP_Session_Tokens`).
    fn end_session(&self, user: UserId, verifier: &str) -> Result<(), UserError>;

    /// `wp_logout()` for `user`: the `Set-Cookie` lines that clear the cookies.
    fn log_out(&self, user: UserId) -> Result<Vec<String>, UserError>;

    /// `wp_validate_auth_cookie( $cookie_value, 'logged_in' )`.
    fn validate_logged_in(&self, cookie_value: &str) -> Option<UserId>;

    /// `LOGGED_IN_COOKIE`.
    fn logged_in_cookie_name(&self) -> String;
}

/// How a session token's session began. Sessions are JWTs for both password and application-password sign-ins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionMethod {
    /// `wp_signon()` with a password.
    Password,
    /// An application password, by its uuid.
    ApplicationPassword {
        /// The application password's uuid.
        uuid: String,
    },
}

/// What a verified session token says.
///
/// `Debug` redacts `session`, the WordPress session's verifier.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionClaims {
    /// The user (`sub`).
    pub user: UserId,
    /// The WordPress session's verifier.
    pub session: String,
    /// How the session began.
    pub method: SessionMethod,
    /// When the token was issued (`iat`), a Unix timestamp.
    pub issued: i64,
    /// When it expires (`exp`), a Unix timestamp.
    pub expires: i64,
    /// The token's id (`jti`).
    pub id: String,
}

impl fmt::Debug for SessionClaims {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionClaims")
            .field("user", &self.user)
            .field("session", &REDACTED)
            .field("method", &self.method)
            .field("issued", &self.issued)
            .field("expires", &self.expires)
            .field("id", &self.id)
            .finish()
    }
}

/// Why a session token was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenRejected {
    /// Not three base64url parts, or a part that doesn't decode.
    Malformed,
    /// The header is not exactly `alg` HS256 and `typ` JWT: an extra or wrong field is this.
    Algorithm,
    /// The signature does not match.
    Signature,
    /// `iss` is not the expected issuer.
    Issuer,
    /// `aud` is not the expected audience.
    Audience,
    /// `exp` has passed.
    Expired,
    /// `nbf` has not come yet.
    NotYetValid,
    /// The WordPress session behind it has ended.
    SessionEnded,
}

impl fmt::Display for TokenRejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TokenRejected::Malformed => "the token is malformed",
            TokenRejected::Algorithm => "the token's header is not HS256 JWT",
            TokenRejected::Signature => "the token's signature does not match",
            TokenRejected::Issuer => "the token's issuer is wrong",
            TokenRejected::Audience => "the token's audience is wrong",
            TokenRejected::Expired => "the token has expired",
            TokenRejected::NotYetValid => "the token is not valid yet",
            TokenRejected::SessionEnded => "the token's session has ended",
        })
    }
}

impl std::error::Error for TokenRejected {}

/// Why a session token could not be issued. Holds nothing secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenIssueError {
    /// The operating system's random source failed, so no token id could be drawn; the message says why.
    Random(String),
}

impl fmt::Display for TokenIssueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenIssueError::Random(why) => write!(f, "the random source failed: {why}"),
        }
    }
}

impl std::error::Error for TokenIssueError {}

/// The admin shell's session tokens: compact JWS (HS256) over a WordPress session.
pub trait SessionTokens {
    /// A compact JWS for the signed-in user's session, or why none could be issued (the caller answers a server
    /// error and signs no one in).
    fn issue(&self, signed_in: &SignedIn, method: SessionMethod)
    -> Result<String, TokenIssueError>;

    /// Checks, in order: three parts; a header of exactly `alg` HS256 and `typ` JWT; the signature, in constant
    /// time; `iss`; `aud`; `exp` and `nbf` against the clock; then [`Authentication::session_active`]. Never
    /// trusts a claim before the signature.
    fn verify(&self, token: &str) -> Result<SessionClaims, TokenRejected>;
}

/// The users whose sessions changed since a cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeSet {
    /// These users' sessions changed.
    Users(Vec<UserId>),
    /// The cursor is unknown or too old: treat every session as changed.
    Reset,
}

/// The session changes a replica polls, so it drops tokens whose sessions ended elsewhere.
pub trait SessionChanges {
    /// The changes since `cursor`, and the cursor to ask from next.
    fn since(&self, cursor: &str) -> (String, ChangeSet);
}

/// `wp_authenticate( $username, $password )` (pluggable.php L690-L741) as a port PHP may rebind. The neutral answer,
/// when PHP binds nothing, is that the Rust rules run: the `authenticate` filter, then `wp_login_failed` for every
/// `WP_Error` but `empty_username` and `empty_password`.
pub trait Authenticator {
    /// What `wp_authenticate()` returns (a `WP_User` or a `WP_Error`), as the caller passed the arguments.
    fn authenticate(
        &self,
        username: &HookValue,
        password: &HookValue,
    ) -> Result<HookValue, UserError>;
}

/// `wp_logout()` (pluggable.php L750-L766) as a port PHP may rebind. The neutral answer, when PHP binds nothing, is
/// that the Rust rules run: the session is destroyed, the cookies cleared and the current user set to 0.
pub trait Logout {
    /// Runs `wp_logout()`.
    fn logout(&self) -> Result<(), UserError>;
}

/// `wp_validate_auth_cookie( $cookie, $scheme )` (pluggable.php L788-L940) as a port PHP may rebind. The neutral
/// answer, when PHP binds nothing, is that the Rust rules validate it.
pub trait AuthCookieValidator {
    /// What `wp_validate_auth_cookie()` returns (the user's id as an `int`, or `false`), as the caller passed the
    /// arguments.
    fn validate(&self, cookie: &HookValue, scheme: &HookValue) -> Result<PhpValue, UserError>;
}

/// `wp_generate_auth_cookie( $user_id, $expiration, $scheme, $token )` (pluggable.php L957-L995) as a port PHP may
/// rebind. The neutral answer, when PHP binds nothing, is that the Rust rules generate it.
pub trait AuthCookieGenerator {
    /// What `wp_generate_auth_cookie()` returns (the cookie's value, or `''` when the user doesn't exist), as the
    /// caller passed the arguments.
    fn generate(
        &self,
        user_id: &HookValue,
        expiration: &HookValue,
        scheme: &HookValue,
        token: &HookValue,
    ) -> Result<PhpValue, UserError>;
}

/// `wp_parse_auth_cookie( $cookie, $scheme )` (pluggable.php L1019-L1055) as a port PHP may rebind. The neutral
/// answer, when PHP binds nothing, is that the Rust rules parse it.
pub trait AuthCookieParser {
    /// What `wp_parse_auth_cookie()` returns (an array of the cookie's `username`, `expiration`, `token`, `hmac` and
    /// `scheme` strings, or `false`), as the caller passed the arguments.
    fn parse(&self, cookie: &HookValue, scheme: &HookValue) -> Result<PhpValue, UserError>;
}

/// `wp_set_auth_cookie( $user_id, $remember, $secure, $token )` (pluggable.php L1077-L1205) as a port PHP may rebind.
/// The neutral answer, when PHP binds nothing, is that the Rust rules set the cookies through
/// [`ResponseCookies`](crate::ResponseCookies).
pub trait AuthCookieSetter {
    /// Runs `wp_set_auth_cookie()` with the arguments as the caller passed them.
    fn set(
        &self,
        user_id: &HookValue,
        remember: &HookValue,
        secure: &HookValue,
        token: &HookValue,
    ) -> Result<(), UserError>;
}

/// `wp_clear_auth_cookie()` (pluggable.php L1214-L1253) as a port PHP may rebind. The neutral answer, when PHP binds
/// nothing, is that the Rust rules clear the cookies through [`ResponseCookies`](crate::ResponseCookies).
pub trait AuthCookieClearer {
    /// Runs `wp_clear_auth_cookie()`.
    fn clear(&self) -> Result<(), UserError>;
}

/// `auth_redirect()` (pluggable.php L1286-L1356) as a port PHP may rebind. The neutral answer, when PHP binds
/// nothing, is that the Rust rules run. Where WordPress redirects and calls `exit`, the request ends through
/// [`Redirects::redirect`](crate::Redirects::redirect).
pub trait AuthRedirect {
    /// Runs `auth_redirect()`: returns when the auth cookie is good, and otherwise ends the request.
    fn auth_redirect(&self) -> Result<(), UserError>;
}

/// Whether an application password still exists: `WP_Application_Passwords::get_user_application_password( $user_id,
/// $uuid )` is not `null` (class-wp-application-passwords.php L221-L231, which phase 8 ports). A session begun by an
/// application password ends when the password does.
///
/// Neutral: `Ok(false)` while `WP_Application_Passwords` isn't declared, which fails closed.
pub trait ApplicationPasswordLookup {
    /// Whether `user` has the application password with this `uuid`.
    fn exists(&self, user: UserId, uuid: &str) -> Result<bool, UserError>;
}

/// The storage half of `WP_Session_Tokens` (class-wp-session-tokens.php L15-L290): the methods a
/// `session_token_manager` class implements, as a port each session store implements (Strategy).
///
/// `WP_User_Meta_Session_Tokens` (the `session_tokens` user meta row) is WordPress's own store. The rules keep the
/// base class's own steps (`hash_token()`, `create()`'s session, `verify()`, `update()`), and reach the store only
/// through these methods, so a store may be replaced in part or whole (another table, a cache, or a PHP class a
/// plugin names).
///
/// A session is the PHP value stored under its verifier (normally an array of `expiration`, `ip`, `ua`, `login` and
/// what `attach_session_information` added), and a verifier is `hash( 'sha256', $token )` in lowercase hex. The raw
/// token never reaches the store.
pub trait SessionManager {
    /// `get_sessions()`: the user's sessions that are still valid, as the PHP array `verifier => session`, in the
    /// stored order. A store holding no sessions answers an empty array.
    fn get_sessions(&self, user: UserId) -> Result<PhpValue, UserError>;

    /// `get_session( $verifier )`: the session stored under `verifier`, or `None` (PHP's `null`) when there is
    /// none.
    fn get_session(&self, user: UserId, verifier: &str) -> Result<Option<PhpValue>, UserError>;

    /// `update_session( $verifier, $session )`: stores a truthy `session` under `verifier`; `None` or a falsy
    /// session removes it.
    fn update_session(
        &self,
        user: UserId,
        verifier: &str,
        session: Option<PhpValue>,
    ) -> Result<(), UserError>;

    /// `destroy_other_sessions( $verifier )`: keeps only the session under `verifier`.
    fn destroy_other_sessions(&self, user: UserId, verifier: &str) -> Result<(), UserError>;

    /// `destroy_all_sessions()`: removes every session of the user.
    fn destroy_all_sessions(&self, user: UserId) -> Result<(), UserError>;

    /// `drop_sessions()`: removes every session of every user (WordPress calls it on uninstall and upgrade).
    fn drop_sessions(&self) -> Result<(), UserError>;
}
