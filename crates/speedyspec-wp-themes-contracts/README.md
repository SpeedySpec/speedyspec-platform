# speedyspec-wp-themes-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-themes-contracts.svg)](https://crates.io/crates/speedyspec-wp-themes-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-themes-contracts/badge.svg)](https://docs.rs/speedyspec-wp-themes-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's theme API contracts: the theme ports the admin calls.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`themes`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/themes).

## What it gives you

- `Themes`: the theme functions the admin's extension routes call. Each method names the WordPress function it stands for and the hooks that function fires.
- `keys::THEMES`: the container key.

## Install

```sh
cargo add speedyspec-wp-themes-contracts
```

## Requirements

Rust 1.99.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
