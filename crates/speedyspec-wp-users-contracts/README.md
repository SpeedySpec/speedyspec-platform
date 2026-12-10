# speedyspec-wp-users-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-users-contracts.svg)](https://crates.io/crates/speedyspec-wp-users-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-users-contracts/badge.svg)](https://docs.rs/speedyspec-wp-users-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's users contracts: roles and capabilities, their store, surfaces, ports and errors.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`identity`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/identity).

## What it gives you

- `RolesState` and `RoleState`: a `WP_Roles` and a `WP_Role` object's properties, each as PHP holds it, plus the
  dynamic ones, in `get_object_vars()` order (`ROLES_PROPERTIES`).
- `RoleSet`, a lenient typed view of the `{$prefix}user_roles` option, and `RoleStore`, the repository that loads and
  saves it for one site.
- `Roles`, the role definitions as a Rust read surface, and `Capabilities`: `map_meta_cap()` and `is_super_admin()`.
- `UserId`, `SiteId` and `RoleName` (bytes, with PHP's array-key rule).
- The ports `map_meta_cap()` and the super admins read through: `CapabilityPosts`, `CapabilityTerms`, `Comments`,
  `ObjectMeta`, `FileMods`, `Constants`, `Sites`, `UserLookup`, `Translator` and `Notices`.
- `User`, the `wp_users` row with its secrets `Redacted`; `UserState`, a `WP_User` object's properties
  (`USER_PROPERTIES`); `UserField`, the fields a user is looked up by.
- `UserRepository`, the reads over `wp_users`, and `Users`, reading users from Rust through the object cache.
- `UserById`, `UserByField` and `UserCacheWarmer`: pluggable.php's `get_userdata()`, `get_user_by()` and
  `cache_users()` as ports PHP may rebind.
- The ports reading users reaches through: `Formatting`, `Microtime` and `CacheCleaners`, plus `SiteFacts` and the
  site, constant, notice, lookup and capability methods phase 1's ports gained, each with a default body.
- `CurrentUser`, the current user from Rust, and `CurrentUserSetter`, `CurrentUserGetter` and `LoggedInCheck`:
  pluggable.php's `wp_set_current_user()`, `wp_get_current_user()` and `is_user_logged_in()` as ports PHP may rebind.
  `IDENTITY` is the key the operation contracts' `Identity` is bound at.
- `UserQueryState`, a `WP_User_Query` object's properties (`USER_QUERY_PROPERTIES`); `UserQueries`, `WP_User_Query`
  and `get_users()` from Rust; `UserCounts`, `count_users()`, `get_user_count()` and the other counting functions.
- The ports the query and the counts reach through: `UserQueryClauses` (`WP_Meta_Query`, `WP_Date_Query`),
  `UserQueryPosts`, `SqlText`, `ActionCounts` and `CountSchedule`, plus `is_main_site()`, the large-network check,
  `wp_trigger_error()` and `wp_parse_args()` on `Sites`, `Notices` and `Formatting`, each with a default body.
- `UserProfiles`: a user's locale, avatar URL and `wp_user_settings`; the display name is the `wp_users` row's,
  through `Users`.
- `Avatars`: `get_avatar_url()` and `get_avatar()` by email address, for the discussion settings screen.
- `Authentication`: `wp_signon()` (`Credentials` to `SignedIn` or `AuthFailure`), application-password sessions,
  WordPress's sessions (`WpSession`), `wp_logout()` and the logged-in cookie.
- `SessionTokens`: the admin shell's JWT session tokens (`SessionClaims`, `SessionMethod`, `TokenIssueError`,
  `TokenRejected`), and `SessionChanges`, the users whose sessions changed since a cursor (`ChangeSet`).
- `Nonces`: `wp_create_nonce()` and `wp_verify_nonce()`.
- `Keys`: `wp_salt()` and `wp_hash()` from Rust, failing closed on a stand-in key. `SaltSource`, `KeyedHasher`,
  `NonceTick`, `NonceCreator`, `NonceVerifier`, `AdminRefererCheck` and `AjaxRefererCheck` are pluggable.php's
  functions as ports PHP may rebind; `SessionTokenSource`, `HashHmac`, `Redirects` and `Die` are the ports they reach
  unported code through. `Constants`, `Sites` and `RequestValues` gain `constant()`, `get_current_network_id()` and
  `$_REQUEST`, each with a default body.
- Writing users: `UserChanges`, the column map `wp_pre_insert_user_data` answers, which `UserRepository`'s `insert`,
  `update`, `delete` and `nicename_owner` take; `UserWrites`, user.php's and wp-admin/includes/user.php's writing
  functions from Rust (`UserWriteResult`); and `PasswordSetter`, pluggable.php's `wp_set_password()` as a port PHP
  may rebind.
- The ports the writes reach through: `Passwords`, `Mailer`, `Links`, `UserPosts` (`UserPostTypeFacts`), `Locales`,
  `Urls`, `ErrorObjects`, `RequestValues`, `AdminNotices`, `MetaRegistration`, `AuthCookieRefresh` and
  `NewUserNotification`, plus `sanitize_title()`, `is_email()`, `wp_specialchars_decode()` and
  `sanitize_text_field()` on `Formatting`.
- The people ports: `UserSessions`, `ApplicationPasswords` (`ApplicationPassword`, `NewApplicationPassword`,
  `AuthorizeRequest`), `PasswordReset` and `RoleWrites`.
- One container key per surface and port, `UserError` for failures, `UserWriteError` for `WP_Error` values, and
  `conformance` suites for `RoleStore` and `UserRepository`.

`NewApplicationPassword` prints its password as `Redacted(..)`. `Credentials`, `SignedIn`, `WpSession`,
`SessionClaims`, `SetCookie`, `UserChanges` and `UserState` write their `Debug` by hand: a password, a password hash,
an activation key, a session verifier, a cookie value or a `Set-Cookie` line never prints. `Redacted` overwrites its
bytes with zeros when it is dropped.

## Sessions and sign-in (phase 7)

- `Authenticator`, `Logout`, `AuthCookieValidator`, `AuthCookieGenerator`, `AuthCookieParser`, `AuthCookieSetter`,
  `AuthCookieClearer` and `AuthRedirect`: pluggable.php's `wp_authenticate()`, `wp_logout()`,
  `wp_validate_auth_cookie()`, `wp_generate_auth_cookie()`, `wp_parse_auth_cookie()`, `wp_set_auth_cookie()`,
  `wp_clear_auth_cookie()` and `auth_redirect()` as ports PHP may rebind, each taking and answering PHP's values as
  the function does.
- `ResponseCookies` sets a `SetCookie`, the seven arguments of PHP's `setcookie()`; its `Debug` redacts the value.
- `ApplicationPasswordLookup` asks whether a user's application password still exists, so an application-password
  session ends with it; it fails closed.
- `SessionManager` is `WP_Session_Tokens`' storage methods (`get_sessions()`, `get_session()`, `update_session()`,
  `destroy_other_sessions()`, `destroy_all_sessions()` and `drop_sessions()`) over verifiers and PHP session values,
  so a session store can be replaced in part or whole; the raw token never reaches it.
- Methods with default bodies on existing ports: `RequestValues::server` and `is_ssl`; `Passwords::check` and
  `needs_rehash`; `Redirects::redirect` (answering `Stop` when the request ended), `set_url_scheme`,
  `nocache_headers` and `force_ssl_admin`; `Urls::lostpassword_url` and `login_url_for`; `Sites::network` (a
  `Network`) and `is_subdomain_install`; and `Constants::define`. Each default is the neutral answer: `None`, `false`,
  `''`, or nothing done.

## Install

```sh
cargo add speedyspec-wp-users-contracts
```

## Requirements

Rust 1.99.

## Example

The stored roles read as a `RoleSet`, which writes back the same array.

```rust
use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_users_contracts::RoleSet;

let key = |s: &str| PhpKey::Str(s.as_bytes().to_vec());
let stored = PhpValue::Array(vec![(
    key("editor"),
    PhpValue::Array(vec![
        (key("name"), PhpValue::Str(b"Editor".to_vec())),
        (key("capabilities"), PhpValue::Array(vec![(key("edit_posts"), PhpValue::Bool(true))])),
    ]),
)]);
let roles = RoleSet::from_php(&stored);
assert_eq!(roles.0[0].1.name, PhpValue::Str(b"Editor".to_vec()));
assert_eq!(roles.to_php(), stored);
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container (`speedyspec-container`). Bind
your own by implementing a surface or port and binding it in its place.

**Surfaces:** `Capabilities`, `CurrentUser`, `Keys`, `RoleStore`, `Roles`, `UserCounts`, `UserQueries`, `UserWrites`, `Users`.

**Ports:** `ActionCounts`, `AdminNotices`, `AuthCookieRefresh`, `CapabilityPosts`, `CapabilityTerms`, `Comments`,
`Constants`, `CountSchedule`, `CurrentUserGetter`, `CurrentUserSetter`, `ErrorObjects`, `FileMods`, `Links`,
`Locales`, `LoggedInCheck`, `Mailer`, `MetaRegistration`, `NewUserNotification`, `Notices`, `ObjectMeta`,
`PasswordSetter`, `Passwords`, `RequestValues`, `Sites`, `SqlText`, `Translator`, `Urls`, `UserLookup`, `UserPosts`,
`UserQueryClauses`, `UserQueryPosts`; for keys and nonces, `AdminRefererCheck`, `AjaxRefererCheck`, `Die`,
`HashHmac`, `KeyedHasher`, `NonceCreator`, `NonceTick`, `NonceVerifier`, `Redirects`, `SaltSource` and
`SessionTokenSource`; for the admin shell, `Authentication`, `Nonces`, `SessionChanges`, `SessionTokens` and
`UserProfiles`; and, for the people screens, `ApplicationPasswords`, `PasswordReset`, `RoleWrites` and
`UserSessions`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
