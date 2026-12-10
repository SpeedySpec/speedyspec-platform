# speedyspec-wp-dashboard-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-dashboard-contracts.svg)](https://crates.io/crates/speedyspec-wp-dashboard-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-dashboard-contracts/badge.svg)](https://docs.rs/speedyspec-wp-dashboard-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's classic dashboard as contracts: the dashboard setup and meta boxes, community events, feeds and the browser and PHP happy checks.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`dashboard`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/dashboard).

Contracts only: nothing implements these yet.

## What it gives you

- `DashboardSetup`: `wp_dashboard_setup()` and the meta box globals, layout and Screen Options, with `DashboardMemento` restoring the globals.
- `CommunityEvents`: `WP_Community_Events`.
- `Feeds`: `fetch_feed()`.
- `HappyChecks`: `wp_check_browser_version()`, `wp_check_php_version()` and the Update PHP URLs.
- `DashboardError`, `EventsError` and `FeedError`: the failures they report.
- `keys`: the container keys.

The dashboard route captures the output of the hooks the dashboard prints with `ScreenScope::capture_action` from `speedyspec-admin-contracts`; this crate has no port for that.

## Install

```sh
cargo add speedyspec-wp-dashboard-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_dashboard_contracts::keys;

assert_eq!(keys::FEEDS, "SpeedySpec\\WpDashboard\\Feeds");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
