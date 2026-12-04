# speedyspec-wp-settings-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-settings-contracts.svg)](https://crates.io/crates/speedyspec-wp-settings-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-settings-contracts/badge.svg)](https://docs.rs/speedyspec-wp-settings-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's settings API ports for the admin API: allowed options, settings errors, sections and fields, option rows.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`settings`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/settings).

## What it gives you

- `AllowedOptions`: `wp_get_allowed_options()` and `_wp_admin_classic_allowed_options()`, as `AllowedGroups`.
- `SettingsErrors` and `SettingsError`: `add_settings_error()` and `get_settings_errors()`.
- `SettingsSections`: the registered sections and fields of a settings page, and their rendered output
  (`SettingsSection`, `SettingsField`, `RenderedPart`).
- `OptionRows` and `OptionRow`: every row of the options table, ordered by name.
- `SettingsApiError`: the failure every fallible port reports (`Hook`, `Db`, `Php`).
- `keys`: the container keys (`ALLOWED_OPTIONS`, `SETTINGS_ERRORS`, `SETTINGS_SECTIONS`, `OPTION_ROWS`).

## Install

```sh
cargo add speedyspec-wp-settings-contracts
```

## Requirements

Rust 1.99.
