# speedyspec-wp-tokens-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-tokens-contracts.svg)](https://crates.io/crates/speedyspec-wp-tokens-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-tokens-contracts/badge.svg)](https://docs.rs/speedyspec-wp-tokens-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

SpeedySpec's fine-grained API token contracts: tokens, route scopes and the ApiTokens port.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** `tokens`.

## What it gives you

- `TokenSecret` (zeroized, redacting `Debug`, shown once), `TokenId` and `TOKEN_PREFIX` (`sst_`).
- `TokenScope`: route patterns (exact, or one trailing `*`), a `TokenAccess` (`Write` implies `Read`) and a
  `BlogScope` (`All`, or a list of blog ids). `scopes_allow` asks whether any scope allows a call.
- `ApiToken`, `IssuedToken` and `VerifiedToken`.
- `ApiTokens`: the port to issue, verify, revoke and list tokens.
- `TokenRejected` (why a secret failed to verify) and `TokenError` (never a driver message or a secret).

## Install

```sh
cargo add speedyspec-wp-tokens-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_tokens_contracts::{BlogScope, TokenAccess, TokenScope, scopes_allow};

let scope = TokenScope::new(
    vec!["ss-admin-api/settings-*".into()],
    TokenAccess::Read,
    BlogScope::All,
)?;
assert!(scopes_allow(&[scope.clone()], "ss-admin-api/settings-general", false, 1));
assert!(!scopes_allow(&[scope], "ss-admin-api/settings-general", true, 1));
# Ok::<(), speedyspec_wp_tokens_contracts::TokenError>(())
```

## Where it fits

This phase ships no implementation. One bound under `SpeedySpec\WpTokens\ApiTokens` is what the hub calls to verify
a token; an area with no implementation bound calls nothing.

**Ports:** `ApiTokens`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
