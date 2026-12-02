# speedyspec-wp-screen-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-screen-contracts.svg)](https://crates.io/crates/speedyspec-wp-screen-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-screen-contracts/badge.svg)](https://docs.rs/speedyspec-wp-screen-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's admin screen contracts: the current screen port and its plain value.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`screen`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/screen).

## What it gives you

- `Screens`: `set_current`, `current`, `restore` and `id_for_hook`, over `WP_Screen` and `set_current_screen()`.
- `ScreenInfo`: the screen's `id`, `base`, `post_type` and `taxonomy`.
- `keys::SCREENS`: the container key.

## Install

```sh
cargo add speedyspec-wp-screen-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_screen_contracts::keys;

assert_eq!(keys::SCREENS, "SpeedySpec\\WpScreen\\Screens");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
