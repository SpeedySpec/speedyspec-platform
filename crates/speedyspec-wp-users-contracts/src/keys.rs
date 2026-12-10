//! The container keys the users implementations and their ports bind under.

/// The role definitions' repository ([`RoleStore`](crate::RoleStore)).
pub const ROLE_STORE: &str = "SpeedySpec\\WpUsers\\RoleStore";
/// The role definitions' read surface ([`Roles`](crate::Roles)).
pub const ROLES: &str = "SpeedySpec\\WpUsers\\Roles";
/// [`Capabilities`](crate::Capabilities).
pub const CAPABILITIES: &str = "SpeedySpec\\WpUsers\\Capabilities";
/// [`CapabilityPosts`](crate::CapabilityPosts).
pub const CAPABILITY_POSTS: &str = "SpeedySpec\\WpUsers\\CapabilityPosts";
/// [`CapabilityTerms`](crate::CapabilityTerms).
pub const CAPABILITY_TERMS: &str = "SpeedySpec\\WpUsers\\CapabilityTerms";
/// [`Comments`](crate::Comments).
pub const COMMENTS: &str = "SpeedySpec\\WpUsers\\Comments";
/// [`ObjectMeta`](crate::ObjectMeta).
pub const OBJECT_META: &str = "SpeedySpec\\WpUsers\\ObjectMeta";
/// [`FileMods`](crate::FileMods).
pub const FILE_MODS: &str = "SpeedySpec\\WpUsers\\FileMods";
/// [`Constants`](crate::Constants).
pub const CONSTANTS: &str = "SpeedySpec\\WpUsers\\Constants";
/// [`Sites`](crate::Sites).
pub const SITES: &str = "SpeedySpec\\WpUsers\\Sites";
/// [`UserLookup`](crate::UserLookup).
pub const USER_LOOKUP: &str = "SpeedySpec\\WpUsers\\UserLookup";
/// [`Translator`](crate::Translator).
pub const TRANSLATOR: &str = "SpeedySpec\\WpUsers\\Translator";
/// [`Notices`](crate::Notices).
pub const NOTICES: &str = "SpeedySpec\\WpUsers\\Notices";
/// The users table's repository ([`UserRepository`](crate::UserRepository)).
pub const USER_REPOSITORY: &str = "SpeedySpec\\WpUsers\\UserRepository";
/// The users read surface ([`Users`](crate::Users)).
pub const USERS: &str = "SpeedySpec\\WpUsers\\Users";
/// `get_userdata()` ([`UserById`](crate::UserById)).
pub const USER_BY_ID: &str = "SpeedySpec\\WpUsers\\UserById";
/// `get_user_by()` ([`UserByField`](crate::UserByField)).
pub const USER_BY_FIELD: &str = "SpeedySpec\\WpUsers\\UserByField";
/// `cache_users()` ([`UserCacheWarmer`](crate::UserCacheWarmer)).
pub const USER_CACHE_WARMER: &str = "SpeedySpec\\WpUsers\\UserCacheWarmer";
/// [`Formatting`](crate::Formatting).
pub const FORMATTING: &str = "SpeedySpec\\WpUsers\\Formatting";
/// [`Microtime`](crate::Microtime).
pub const MICROTIME: &str = "SpeedySpec\\WpUsers\\Microtime";
/// [`CacheCleaners`](crate::CacheCleaners).
pub const CACHE_CLEANERS: &str = "SpeedySpec\\WpUsers\\CacheCleaners";
/// The current user's Rust surface ([`CurrentUser`](crate::CurrentUser)).
pub const CURRENT_USER: &str = "SpeedySpec\\WpUsers\\CurrentUser";
/// `wp_set_current_user()` ([`CurrentUserSetter`](crate::CurrentUserSetter)).
pub const CURRENT_USER_SETTER: &str = "SpeedySpec\\WpUsers\\CurrentUserSetter";
/// `wp_get_current_user()` ([`CurrentUserGetter`](crate::CurrentUserGetter)).
pub const CURRENT_USER_GETTER: &str = "SpeedySpec\\WpUsers\\CurrentUserGetter";
/// `is_user_logged_in()` ([`LoggedInCheck`](crate::LoggedInCheck)).
pub const LOGGED_IN_CHECK: &str = "SpeedySpec\\WpUsers\\LoggedInCheck";
/// The capability check the operation, REST, abilities and admin areas ask through. The operation contracts'
/// `Identity` (`speedyspec-operation-contracts`) is bound here, and the runtime's `IdentityProxy` resolves this key on
/// every call, falling back to the PHP adapter when nothing is bound. The key lives in the users contracts because
/// the users port binds it; the trait stays the operation contracts'.
pub const IDENTITY: &str = "SpeedySpec\\WpUsers\\Identity";
/// `WP_User_Query` and `get_users()` ([`UserQueries`](crate::UserQueries)).
pub const USER_QUERIES: &str = "SpeedySpec\\WpUsers\\UserQueries";
/// user.php's counting functions ([`UserCounts`](crate::UserCounts)).
pub const USER_COUNTS: &str = "SpeedySpec\\WpUsers\\UserCounts";
/// [`UserQueryClauses`](crate::UserQueryClauses).
pub const USER_QUERY_CLAUSES: &str = "SpeedySpec\\WpUsers\\UserQueryClauses";
/// [`UserQueryPosts`](crate::UserQueryPosts).
pub const USER_QUERY_POSTS: &str = "SpeedySpec\\WpUsers\\UserQueryPosts";
/// [`SqlText`](crate::SqlText).
pub const SQL_TEXT: &str = "SpeedySpec\\WpUsers\\SqlText";
/// [`ActionCounts`](crate::ActionCounts).
pub const ACTION_COUNTS: &str = "SpeedySpec\\WpUsers\\ActionCounts";
/// [`CountSchedule`](crate::CountSchedule).
pub const COUNT_SCHEDULE: &str = "SpeedySpec\\WpUsers\\CountSchedule";
/// [`UserProfiles`](crate::UserProfiles).
pub const USER_PROFILES: &str = "SpeedySpec\\WpUsers\\UserProfiles";
/// [`Authentication`](crate::Authentication).
pub const AUTHENTICATION: &str = "SpeedySpec\\WpUsers\\Authentication";
/// [`SessionChanges`](crate::SessionChanges).
pub const SESSION_CHANGES: &str = "SpeedySpec\\WpUsers\\SessionChanges";
/// [`SessionTokens`](crate::SessionTokens).
pub const SESSION_TOKENS: &str = "SpeedySpec\\WpUsers\\SessionTokens";
/// [`Nonces`](crate::Nonces).
pub const NONCES: &str = "SpeedySpec\\WpUsers\\Nonces";
/// The write surface ([`UserWrites`](crate::UserWrites)).
pub const USER_WRITES: &str = "SpeedySpec\\WpUsers\\UserWrites";
/// pluggable.php's `wp_set_password()` ([`PasswordSetter`](crate::PasswordSetter)).
pub const PASSWORD_SETTER: &str = "SpeedySpec\\WpUsers\\PasswordSetter";
/// [`Passwords`](crate::Passwords).
pub const PASSWORDS: &str = "SpeedySpec\\WpUsers\\Passwords";
/// [`Mailer`](crate::Mailer).
pub const MAILER: &str = "SpeedySpec\\WpUsers\\Mailer";
/// [`Links`](crate::Links).
pub const LINKS: &str = "SpeedySpec\\WpUsers\\Links";
/// [`UserPosts`](crate::UserPosts).
pub const USER_POSTS: &str = "SpeedySpec\\WpUsers\\UserPosts";
/// [`Locales`](crate::Locales).
pub const LOCALES: &str = "SpeedySpec\\WpUsers\\Locales";
/// [`Urls`](crate::Urls).
pub const URLS: &str = "SpeedySpec\\WpUsers\\Urls";
/// [`ErrorObjects`](crate::ErrorObjects).
pub const ERROR_OBJECTS: &str = "SpeedySpec\\WpUsers\\ErrorObjects";
/// [`RequestValues`](crate::RequestValues).
pub const REQUEST_VALUES: &str = "SpeedySpec\\WpUsers\\RequestValues";
/// [`AdminNotices`](crate::AdminNotices).
pub const ADMIN_NOTICES: &str = "SpeedySpec\\WpUsers\\AdminNotices";
/// [`MetaRegistration`](crate::MetaRegistration).
pub const META_REGISTRATION: &str = "SpeedySpec\\WpUsers\\MetaRegistration";
/// [`AuthCookieRefresh`](crate::AuthCookieRefresh).
pub const AUTH_COOKIE_REFRESH: &str = "SpeedySpec\\WpUsers\\AuthCookieRefresh";
/// [`NewUserNotification`](crate::NewUserNotification).
pub const NEW_USER_NOTIFICATION: &str = "SpeedySpec\\WpUsers\\NewUserNotification";
/// [`Avatars`](crate::Avatars).
pub const AVATARS: &str = "SpeedySpec\\WpUsers\\Avatars";
/// The keys' Rust surface ([`Keys`](crate::Keys)).
pub const KEYS: &str = "SpeedySpec\\WpUsers\\Keys";
/// `wp_salt()` ([`SaltSource`](crate::SaltSource)).
pub const SALT_SOURCE: &str = "SpeedySpec\\WpUsers\\SaltSource";
/// `wp_hash()` ([`KeyedHasher`](crate::KeyedHasher)).
pub const KEYED_HASHER: &str = "SpeedySpec\\WpUsers\\KeyedHasher";
/// `wp_nonce_tick()` ([`NonceTick`](crate::NonceTick)).
pub const NONCE_TICK: &str = "SpeedySpec\\WpUsers\\NonceTick";
/// `wp_create_nonce()` ([`NonceCreator`](crate::NonceCreator)).
pub const NONCE_CREATOR: &str = "SpeedySpec\\WpUsers\\NonceCreator";
/// `wp_verify_nonce()` ([`NonceVerifier`](crate::NonceVerifier)).
pub const NONCE_VERIFIER: &str = "SpeedySpec\\WpUsers\\NonceVerifier";
/// `check_admin_referer()` ([`AdminRefererCheck`](crate::AdminRefererCheck)).
pub const ADMIN_REFERER_CHECK: &str = "SpeedySpec\\WpUsers\\AdminRefererCheck";
/// `check_ajax_referer()` ([`AjaxRefererCheck`](crate::AjaxRefererCheck)).
pub const AJAX_REFERER_CHECK: &str = "SpeedySpec\\WpUsers\\AjaxRefererCheck";
/// `wp_get_session_token()` ([`SessionTokenSource`](crate::SessionTokenSource)).
pub const SESSION_TOKEN_SOURCE: &str = "SpeedySpec\\WpUsers\\SessionTokenSource";
/// PHP's `hash_hmac()` and `hash_hmac_algos()` ([`HashHmac`](crate::HashHmac)).
pub const HASH_HMAC: &str = "SpeedySpec\\WpUsers\\HashHmac";
/// `admin_url()` and `wp_get_referer()` ([`Redirects`](crate::Redirects)).
pub const REDIRECTS: &str = "SpeedySpec\\WpUsers\\Redirects";
/// `wp_nonce_ays()`, `wp_die()`, `die` and `wp_doing_ajax()` ([`Die`](crate::Die)).
pub const DIE: &str = "SpeedySpec\\WpUsers\\Die";
/// [`UserSessions`](crate::UserSessions).
pub const USER_SESSIONS: &str = "SpeedySpec\\WpUsers\\UserSessions";
/// [`ApplicationPasswords`](crate::ApplicationPasswords).
pub const APPLICATION_PASSWORDS: &str = "SpeedySpec\\WpUsers\\ApplicationPasswords";
/// [`PasswordReset`](crate::PasswordReset).
pub const PASSWORD_RESET: &str = "SpeedySpec\\WpUsers\\PasswordReset";
/// [`RoleWrites`](crate::RoleWrites).
pub const ROLE_WRITES: &str = "SpeedySpec\\WpUsers\\RoleWrites";
/// `wp_generate_auth_cookie()` ([`AuthCookieGenerator`](crate::AuthCookieGenerator)).
pub const AUTH_COOKIE_GENERATOR: &str = "SpeedySpec\\WpUsers\\AuthCookieGenerator";
/// `wp_parse_auth_cookie()` ([`AuthCookieParser`](crate::AuthCookieParser)).
pub const AUTH_COOKIE_PARSER: &str = "SpeedySpec\\WpUsers\\AuthCookieParser";
/// `wp_validate_auth_cookie()` ([`AuthCookieValidator`](crate::AuthCookieValidator)).
pub const AUTH_COOKIE_VALIDATOR: &str = "SpeedySpec\\WpUsers\\AuthCookieValidator";
/// `wp_set_auth_cookie()` ([`AuthCookieSetter`](crate::AuthCookieSetter)).
pub const AUTH_COOKIE_SETTER: &str = "SpeedySpec\\WpUsers\\AuthCookieSetter";
/// `wp_clear_auth_cookie()` ([`AuthCookieClearer`](crate::AuthCookieClearer)).
pub const AUTH_COOKIE_CLEARER: &str = "SpeedySpec\\WpUsers\\AuthCookieClearer";
/// `wp_authenticate()` ([`Authenticator`](crate::Authenticator)).
pub const AUTHENTICATOR: &str = "SpeedySpec\\WpUsers\\Authenticator";
/// `wp_logout()` ([`Logout`](crate::Logout)).
pub const LOGOUT: &str = "SpeedySpec\\WpUsers\\Logout";
/// `auth_redirect()` ([`AuthRedirect`](crate::AuthRedirect)).
pub const AUTH_REDIRECT: &str = "SpeedySpec\\WpUsers\\AuthRedirect";
/// PHP's `setcookie()` ([`ResponseCookies`](crate::ResponseCookies)).
pub const RESPONSE_COOKIES: &str = "SpeedySpec\\WpUsers\\ResponseCookies";
/// [`ApplicationPasswordLookup`](crate::ApplicationPasswordLookup).
pub const APPLICATION_PASSWORD_LOOKUP: &str = "SpeedySpec\\WpUsers\\ApplicationPasswordLookup";
/// The session store behind `WP_Session_Tokens` ([`SessionManager`](crate::SessionManager)).
pub const SESSION_MANAGER: &str = "SpeedySpec\\WpUsers\\SessionManager";
