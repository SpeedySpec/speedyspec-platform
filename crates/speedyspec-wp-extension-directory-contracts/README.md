# speedyspec-wp-extension-directory-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-extension-directory-contracts.svg)](https://crates.io/crates/speedyspec-wp-extension-directory-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-extension-directory-contracts/badge.svg)](https://docs.rs/speedyspec-wp-extension-directory-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's extension directory contracts: plugins_api() and themes_api(), the WordPress.org plugin and theme directory.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`extension-directory`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/extension-directory).

## What it gives you

- `ExtensionDirectory`: `plugins_api()` and `themes_api()`, with the filters inside them.
- `DirectoryError`: the `WP_Error` they return, as data.
- `keys::EXTENSION_DIRECTORY`: the container key.

## Install

```sh
cargo add speedyspec-wp-extension-directory-contracts
```

## Requirements

Rust 1.99.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
