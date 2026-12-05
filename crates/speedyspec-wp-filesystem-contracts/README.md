# speedyspec-wp-filesystem-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-filesystem-contracts.svg)](https://crates.io/crates/speedyspec-wp-filesystem-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-filesystem-contracts/badge.svg)](https://docs.rs/speedyspec-wp-filesystem-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's filesystem API contracts: the filesystem method and connection ports and the theme and plugin file editor.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`filesystem`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/filesystem).

## What it gives you

- `Filesystem`: `get_filesystem_method()`, `WP_Filesystem()`, the connection transports and the `FTP_*` constants.
- `FileEditor`: `wp_edit_theme_plugin_file()`, with the loopback credential it checks the edit with.
- `FsContext`, `FsMethod`, `Transports`, `Resolved`, `FsCredentials`, `ConnectionType`, `FsConstants` and `FsError`.
- `Secret`: a password, key or cookie value whose `Debug` prints `[redacted]` and that never serializes.
- `keys::FILESYSTEM` and `keys::FILE_EDITOR`: the container keys.

## Install

```sh
cargo add speedyspec-wp-filesystem-contracts
```

## Requirements

Rust 1.99.

## Example

A secret never prints.

```rust
use speedyspec_wp_filesystem_contracts::Secret;

let password = Secret::new("hunter2".to_owned());
assert_eq!(format!("{password:?}"), "[redacted]");
assert_eq!(password.as_str(), "hunter2");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
