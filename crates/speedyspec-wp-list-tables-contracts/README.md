# speedyspec-wp-list-tables-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-list-tables-contracts.svg)](https://crates.io/crates/speedyspec-wp-list-tables-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-list-tables-contracts/badge.svg)](https://docs.rs/speedyspec-wp-list-tables-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's classic admin list tables as a contract: the screen entry, isolated main query, columns, rows, views and pagination the admin answers use.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`list-tables`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/list-tables).

## What it gives you

- `ListTables`: `build`, a Facade over `WP_Posts_List_Table`, `WP_Media_List_Table`, `WP_Terms_List_Table`, `WP_Comments_List_Table` and `WP_Links_List_Table`.
- `ListRequest`, `ListTable` and `ListPart`: which table, which screen, the scalar list query and the parts to build.
- `ListParts`: the part key to the reference's JSON for it.
- `ListTableError`: the `admin_list_table_failed` failure (500).
- `keys::LIST_TABLES`: the container key.

## Install

```sh
cargo add speedyspec-wp-list-tables-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_list_tables_contracts::keys;

assert_eq!(keys::LIST_TABLES, "SpeedySpec\\WpListTables\\ListTables");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
