# speedyspec-wp-upgrader-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-upgrader-contracts.svg)](https://crates.io/crates/speedyspec-wp-upgrader-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-upgrader-contracts/badge.svg)](https://docs.rs/speedyspec-wp-upgrader-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's upgrader contracts: the plugin and theme upgrader, the skin it reports to and the uploaded package attachments.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`upgrader`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/upgrader).

## What it gives you

- `Upgrader`: `Plugin_Upgrader` and `Theme_Upgrader`, `bulk_upgrade()` and `install()`. Each method names the WordPress function it stands for and the hooks that function fires.
- `UpgraderSkin`: the admin's skin, passed in as a strategy; it answers `WP_Upgrader_Skin`'s calls as data.
- `UploadedPackages`: the private `upgrader` attachments between an upload and an install.
- `ExtensionKind`, `PackageSource`, `UpgradeOutcome`, `InstallOutcome`, `UpgraderError` and `PackageError`.
- `keys::UPGRADER` and `keys::UPLOADED_PACKAGES`: the container keys.

## Install

```sh
cargo add speedyspec-wp-upgrader-contracts
```

## Requirements

Rust 1.99.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
