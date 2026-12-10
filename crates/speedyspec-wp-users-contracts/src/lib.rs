#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! WordPress's users contracts. This release holds the roles and capabilities module, the reading half of the
//! users module, the current user, the user query and counts, and the profiles, authentication, session and nonces
//! modules the admin shell reads through, and writing users.
//!
//! - [`RolesState`] and [`RoleState`] hold a `WP_Roles` and a `WP_Role` object's properties as PHP holds them.
//! - [`RoleSet`] is the `{$prefix}user_roles` option as typed entries, and [`RoleStore`] is the repository over it.
//! - [`Roles`] reads the role definitions from Rust; [`Capabilities`] maps meta capabilities and checks super admins.
//! - [`UserError`] is a failure the users API cannot hide.
//! - [`CapabilityPosts`], [`CapabilityTerms`], [`Comments`], [`ObjectMeta`], [`FileMods`], [`Constants`], [`Sites`],
//!   [`UserLookup`], [`Translator`] and [`Notices`] are the ports the implementations read through.
//! - [`User`] is the `wp_users` row, with [`Redacted`] secrets; [`UserState`] holds a `WP_User` object's properties;
//!   [`UserRepository`] reads the table; [`Users`] reads users from Rust through the object cache.
//! - [`UserById`], [`UserByField`] and [`UserCacheWarmer`] are pluggable.php's `get_userdata()`, `get_user_by()` and
//!   `cache_users()` as ports PHP may rebind.
//! - [`Formatting`], [`Microtime`] and [`CacheCleaners`] are the ports reading users reaches unported code through;
//!   [`SiteFacts`] is what `get_blogs_of_user()` reads from a site, and [`UserWriteError`] a `WP_Error` value.
//! - [`CurrentUser`] is the current user from Rust; [`CurrentUserSetter`], [`CurrentUserGetter`] and
//!   [`LoggedInCheck`] are pluggable.php's `wp_set_current_user()`, `wp_get_current_user()` and `is_user_logged_in()`
//!   as ports PHP may rebind. [`IDENTITY`] is the key the operation contracts' `Identity` is bound at.
//! - [`UserQueryState`] holds a `WP_User_Query` object's properties; [`UserQueries`] is `WP_User_Query` and
//!   `get_users()` from Rust, and [`UserCounts`] user.php's counting functions.
//! - [`UserQueryClauses`], [`UserQueryPosts`], [`SqlText`], [`ActionCounts`] and [`CountSchedule`] are the ports the
//!   query and the counts reach the meta and date queries, post.php, wpdb's text helpers, `did_action()` and cron
//!   through; [`Sites`], [`Notices`] and [`Formatting`] gain `is_main_site()`, `wp_is_large_network( 'users' )`,
//!   `wp_trigger_error()` and `wp_parse_args()`, each with a default body.
//! - [`UserProfiles`] reads a user's locale and avatar and keeps the user's `wp_user_settings`.
//! - [`Authentication`] signs in ([`Credentials`] to [`SignedIn`] or [`AuthFailure`]) and out, and keeps WordPress's
//!   sessions ([`WpSession`]); [`SessionTokens`] issues and verifies the admin shell's JWT session tokens
//!   ([`SessionClaims`], [`SessionMethod`], [`TokenIssueError`], [`TokenRejected`]); [`SessionChanges`] answers which
//!   users' sessions changed ([`ChangeSet`]).
//! - [`Nonces`] creates and verifies WordPress's nonces. [`Keys`] is `wp_salt()` and `wp_hash()` from Rust and fails
//!   closed; [`SaltSource`], [`KeyedHasher`], [`NonceTick`], [`NonceCreator`], [`NonceVerifier`], [`AdminRefererCheck`]
//!   and [`AjaxRefererCheck`] are pluggable.php's functions as ports PHP may rebind; [`SessionTokenSource`],
//!   [`HashHmac`], [`Redirects`] and [`Die`] are the ports they reach unported code through; [`Constants`], [`Sites`]
//!   and [`RequestValues`] gain `constant()`, `get_current_network_id()` and `$_REQUEST`, each with a default body.
//! - [`UserChanges`] is the column map a repository write receives (`wp_pre_insert_user_data`'s answer);
//!   [`UserRepository`] inserts, updates and deletes rows and finds a nicename's owner. [`UserWrites`] is user.php's
//!   and wp-admin/includes/user.php's writing functions from Rust, answering [`UserWriteResult`];
//!   [`PasswordSetter`] is pluggable.php's `wp_set_password()` as a port PHP may rebind.
//! - [`Passwords`], [`Mailer`], [`Links`], [`UserPosts`] ([`UserPostTypeFacts`]), [`Locales`], [`Urls`],
//!   [`ErrorObjects`], [`RequestValues`], [`AdminNotices`], [`MetaRegistration`], [`AuthCookieRefresh`] and
//!   [`NewUserNotification`] are the ports the writes reach code they don't own through; [`Formatting`] gains
//!   `sanitize_title()`, `is_email()`, `wp_specialchars_decode()` and `sanitize_text_field()`.

//! - [`UserSessions`], [`ApplicationPasswords`] ([`ApplicationPassword`], [`NewApplicationPassword`],
//!   [`AuthorizeRequest`]), [`PasswordReset`] and [`RoleWrites`] are the people ports the admin's users screens read
//!   through.
//! - Sessions and sign-in (phase 7): [`Authenticator`], [`Logout`], [`AuthCookieValidator`], [`AuthCookieGenerator`],
//!   [`AuthCookieParser`], [`AuthCookieSetter`], [`AuthCookieClearer`] and [`AuthRedirect`] are pluggable.php's
//!   `wp_authenticate()`, `wp_logout()`, auth-cookie functions and `auth_redirect()` as ports PHP may rebind;
//!   [`ResponseCookies`] sets a [`SetCookie`] through PHP's `setcookie()`; [`ApplicationPasswordLookup`] asks whether
//!   an application password still exists. [`SessionManager`] is `WP_Session_Tokens`' storage methods, the port a
//!   session store implements. [`RequestValues`], [`Passwords`], [`Redirects`] ([`Stop`]), [`Urls`],
//!   [`Sites`] ([`Network`]) and [`Constants`] gain `$_SERVER`, `is_ssl()`, `wp_check_password()`,
//!   `wp_password_needs_rehash()`, `wp_redirect()` and `exit`, `set_url_scheme()`, `nocache_headers()`,
//!   `force_ssl_admin()`, `wp_lostpassword_url()`, `wp_login_url()`, `get_network()`, `is_subdomain_install()` and
//!   `define()`, each with a default body.

mod auth;
mod avatars;
mod capabilities;
#[cfg(feature = "conformance")]
pub mod conformance;
mod cookies;
mod error;
mod keys;
mod names;
mod nonces;
mod people;
mod profiles;
mod salts;
mod users;

pub use auth::{
    ApplicationPasswordLookup, AuthCookieClearer, AuthCookieGenerator, AuthCookieParser,
    AuthCookieSetter, AuthCookieValidator, AuthFailure, AuthRedirect, Authentication,
    Authenticator, ChangeSet, Credentials, Logout, SessionChanges, SessionClaims, SessionManager,
    SessionMethod, SessionTokens, SignedIn, TokenIssueError, TokenRejected, WpSession,
};
pub use avatars::Avatars;
pub use capabilities::{
    BlockContextFacts, Capabilities, CapabilityPosts, CapabilityTerms, Comments, Constants,
    FileMods, Network, Notices, ObjectMeta, PostFacts, PostTypeFacts, ROLES_PROPERTIES, RoleEntry,
    RoleSet, RoleState, RoleStore, Roles, RolesState, Sites, StatusFacts, TermFacts, Translator,
    UserLookup,
};
pub use cookies::{ResponseCookies, SetCookie};
pub use error::UserError;
pub use keys::{
    ACTION_COUNTS, ADMIN_NOTICES, ADMIN_REFERER_CHECK, AJAX_REFERER_CHECK,
    APPLICATION_PASSWORD_LOOKUP, APPLICATION_PASSWORDS, AUTH_COOKIE_CLEARER, AUTH_COOKIE_GENERATOR,
    AUTH_COOKIE_PARSER, AUTH_COOKIE_REFRESH, AUTH_COOKIE_SETTER, AUTH_COOKIE_VALIDATOR,
    AUTH_REDIRECT, AUTHENTICATION, AUTHENTICATOR, AVATARS, CACHE_CLEANERS, CAPABILITIES,
    CAPABILITY_POSTS, CAPABILITY_TERMS, COMMENTS, CONSTANTS, COUNT_SCHEDULE, CURRENT_USER,
    CURRENT_USER_GETTER, CURRENT_USER_SETTER, DIE, ERROR_OBJECTS, FILE_MODS, FORMATTING, HASH_HMAC,
    IDENTITY, KEYED_HASHER, KEYS, LINKS, LOCALES, LOGGED_IN_CHECK, LOGOUT, MAILER,
    META_REGISTRATION, MICROTIME, NEW_USER_NOTIFICATION, NONCE_CREATOR, NONCE_TICK, NONCE_VERIFIER,
    NONCES, NOTICES, OBJECT_META, PASSWORD_RESET, PASSWORD_SETTER, PASSWORDS, REDIRECTS,
    REQUEST_VALUES, RESPONSE_COOKIES, ROLE_STORE, ROLE_WRITES, ROLES, SALT_SOURCE, SESSION_CHANGES,
    SESSION_MANAGER, SESSION_TOKEN_SOURCE, SESSION_TOKENS, SITES, SQL_TEXT, TRANSLATOR, URLS,
    USER_BY_FIELD, USER_BY_ID, USER_CACHE_WARMER, USER_COUNTS, USER_LOOKUP, USER_POSTS,
    USER_PROFILES, USER_QUERIES, USER_QUERY_CLAUSES, USER_QUERY_POSTS, USER_REPOSITORY,
    USER_SESSIONS, USER_WRITES, USERS,
};
pub use names::{RoleName, SiteId, UserId};
pub use nonces::{
    AdminRefererCheck, AjaxRefererCheck, Die, HashHmac, NonceCreator, NonceTick, NonceVerifier,
    Nonces, Redirects, SessionTokenSource, Stop,
};
pub use people::{
    ApplicationPassword, ApplicationPasswords, AuthorizeRequest, NewApplicationPassword,
    PasswordReset, RoleWrites, UserSessions,
};
pub use profiles::UserProfiles;
pub use salts::{KeyedHasher, Keys, SaltSource};
pub use users::{
    ActionCounts, AdminNotices, AuthCookieRefresh, CacheCleaners, CountSchedule, CurrentUser,
    CurrentUserGetter, CurrentUserSetter, ErrorObjects, Formatting, Links, Locales, LoggedInCheck,
    Mailer, MetaRegistration, Microtime, NewUserNotification, PasswordSetter, Passwords, Redacted,
    RequestValues, SiteFacts, SqlText, USER_COLUMNS, USER_PROPERTIES, USER_QUERY_PROPERTIES, Urls,
    User, UserByField, UserById, UserCacheWarmer, UserChanges, UserCounts, UserField,
    UserPostTypeFacts, UserPosts, UserQueries, UserQueryClauses, UserQueryPosts, UserQueryState,
    UserRepository, UserState, UserWriteError, UserWriteResult, UserWrites, Users,
};
