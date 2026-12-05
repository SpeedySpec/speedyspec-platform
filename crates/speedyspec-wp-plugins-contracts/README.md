# speedyspec-wp-plugins-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-plugins-contracts.svg)](https://crates.io/crates/speedyspec-wp-plugins-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-plugins-contracts/badge.svg)](https://docs.rs/speedyspec-wp-plugins-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's plugin API contracts: the plugin ports the admin calls.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`plugins`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/plugins).

## What it gives you

- `Plugins`: the plugin functions the admin's extension routes call. Each method names the WordPress function it stands for and the hooks that function fires.
- `keys::PLUGINS`: the container key.

## Features

- `implement`: `PluginFile::from_validated`, for `Plugins` implementations and test fakes. Enable it only in adapter crates.
- `testing`: `PluginFile::for_tests`, so tests can build a file without a `Plugins` implementation.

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
