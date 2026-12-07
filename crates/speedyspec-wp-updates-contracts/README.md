# speedyspec-wp-updates-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-updates-contracts.svg)](https://crates.io/crates/speedyspec-wp-updates-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-updates-contracts/badge.svg)](https://docs.rs/speedyspec-wp-updates-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's update contracts: the plugin and theme update checks and auto-update settings.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`updates`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/updates).

## What it gives you

- `UpdateChecks`: `wp_update_plugins()`, `wp_update_themes()`, the update transients and `wp_get_update_data()`.
- `AutoUpdates`: `wp_is_auto_update_enabled_for_type()` and `wp_get_auto_update_message()`.
- `UpdateCounts`, and `ExtensionKind` re-exported from `speedyspec-wp-upgrader-contracts`.
- `keys::UPDATE_CHECKS` and `keys::AUTO_UPDATES`: the container keys.

## Install

```sh
cargo add speedyspec-wp-updates-contracts
```

## Requirements

Rust 1.99.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
