# speedyspec-wp-scripts-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-scripts-contracts.svg)](https://crates.io/crates/speedyspec-wp-scripts-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-scripts-contracts/badge.svg)](https://docs.rs/speedyspec-wp-scripts-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's script and style dependency contracts: the queue, registered handles, load order and script modules.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`scripts`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/scripts).

## What it gives you

- `Dependencies`: the queue, registrations, load order, URLs and translations of `wp_scripts()` or `wp_styles()`.
- `Dependency` and `DependencyKind`: a registration (with a style's conditional comment and right-to-left
  stylesheet) and which registry it is in.
- `ScriptModules`: script module URLs by id.
- `keys`: the container keys.

## Install

```sh
cargo add speedyspec-wp-scripts-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_scripts_contracts::keys;

assert_eq!(keys::STYLES, "SpeedySpec\\WpScripts\\Styles");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
