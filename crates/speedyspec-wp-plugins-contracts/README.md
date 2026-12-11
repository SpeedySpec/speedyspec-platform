# speedyspec-wp-plugins-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-plugins-contracts.svg)](https://crates.io/crates/speedyspec-wp-plugins-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-plugins-contracts/badge.svg)](https://docs.rs/speedyspec-wp-plugins-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's plugin API contracts: the plugin ports the admin calls.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`plugins`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/plugins).

## What it gives you

- `Plugins`: the plugin functions the admin's extension routes call. Each method names the WordPress function it stands for and the hooks that function fires.
- `PluginCatalog` (`get_mu_plugins()`, `get_dropins()`, `_get_dropins()`) and `PluginState` (`validate_plugin_requirements()`, `validate_active_plugins()`, `is_plugin_paused()`, `wp_get_plugin_error()`): driving ports apart from `Plugins`.
- `PluginCode`, `PluginEnvironment`, `PausedPlugins`, `PluginDependencies`, `PluginTextDomains` and `LegacyPluginDeletion`: the driven ports a native implementation calls out through to PHP and unported WordPress.
- `PHP_ERROR_CODE` and `PHP_EXCEPTION_CODE`: the `WP_Error` codes for a PHP `Error` or `Exception` that escaped plugin code, as the admin API's extension guard reads them.
- `keys`: the container key of every trait and port.

## Features

- `implement`: `PluginFile::from_validated`, for `Plugins` implementations and test fakes. Enable it only in adapter crates.
- `testing`: `PluginFile::for_tests`, so tests can build a file without a `Plugins` implementation, and `testing::Fake*`, in-memory fakes of every trait and port.
- `conformance`: `conformance::plugins_read_suite`, the read checks every `Plugins` implementation passes.

## Install

```sh
cargo add speedyspec-wp-plugins-contracts
```

## Requirements

Rust 1.99.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
