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
- One container key per surface and port, `UserError` for failures, and a `conformance` suite for `RoleStore`.

Later minor releases add the users, nonces and sessions modules.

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

**Surfaces:** `Capabilities`, `RoleStore`, `Roles`.

**Ports:** `CapabilityPosts`, `CapabilityTerms`, `Comments`, `Constants`, `FileMods`, `Notices`, `ObjectMeta`, `Sites`,
`Translator`, `UserLookup`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
