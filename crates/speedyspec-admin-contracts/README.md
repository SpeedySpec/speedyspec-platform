# speedyspec-admin-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-admin-contracts.svg)](https://crates.io/crates/speedyspec-admin-contracts)
[![docs.rs](https://docs.rs/speedyspec-admin-contracts/badge.svg)](https://docs.rs/speedyspec-admin-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

The SpeedySpec admin API's contracts: admin pages, menus, admin routes and their registries.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`admin`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/admin).

## What it gives you

- `AdminPath`, `ContractId` and `RouteName`: validated page paths, component contract ids and admin route names.
- `AdminPage`, `MenuPlacement`, `HelpTab`, `ComponentReplacement` and `SlotModule`: what `register_admin_page()`
  and its companions register.
- `MenuEntry`, `MenuTree` and `MenuSource`: the admin menu and where its entries come from.
- `AdminRoute`, `RouteHandler`, `PlainRouteHandler`, `AdminCall` and `AdminReply`: routes under `ss-admin-api/v1`,
  answered by plain Rust or by an operation.
- `PageRegistry`, `RouteRegistry` and `Registrar`: where pages and routes are registered, and what registers them.
- `AdminContext`: where a screen runs (`site`, `network` or `user`).
- `OriginPattern`, `AdminOrigins` and `AdminBase`: the origins a detached admin may be served from, and the base
  URL a request names.
- `ClassicEnvironment`, `ScreenScope`, `ClassicAdmin`, `ScreenCallback`, `ScreenEntry`, `FormPost`,
  `CapturedOutput`, `CapturedAsset(s)`, `Interrupted`, `ScreenRender` and `RedirectTarget`: the classic admin's
  ports and values.
- `WriteScope`, `BulkActions`, `BulkOutcome`, `PrivacyStep` and `StepEnd`: the write scope, bulk actions and
  privacy-step ports, plus `BulkHandlers`, `BulkRun` and `DieCapture` (`wp_die()` as an error, and the upload's
  prefilter bracket).
- `AnswerBuilders`, `AnswerFamily`, `CoreBuilder` and `BuiltAnswer`: the `wp_admin_{post,term,comment}_answer_builders`
  filters.
- `unavailable_reply` and `with_unavailable`: what a caller sees when a WordPress area a route needs is not
  converted yet.

## Install

```sh
cargo add speedyspec-admin-contracts
```

## Requirements

Rust 1.99.

## Example

A write whose WordPress area has nothing bound answers 501.

```rust
use speedyspec_admin_contracts::{RouteName, unavailable_reply};

assert!(RouteName::new("ss-admin-api/router").is_ok());
assert_eq!(unavailable_reply("users").status, 501);
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container (`speedyspec-container`). Bind
your own by implementing a port and binding it in their place; a PHP implementation replaces it through the
seam's PHP twin.

**Ports:** `AnswerBuilders`, `BulkActions`, `BulkHandlers`, `ClassicAdmin`, `ClassicEnvironment`, `DieCapture`, `MenuSource`, `PageCapabilityFilter`, `PageDataSource`,
`PageRegistry`, `PlainRouteHandler`, `PrivacyStep`, `RouteRegistry`, `ScreenCallback`, `ScreenScope`,
`WriteScope`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
