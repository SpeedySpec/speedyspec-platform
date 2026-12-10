# speedyspec-wp-links-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-links-contracts.svg)](https://crates.io/crates/speedyspec-wp-links-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-links-contracts/badge.svg)](https://docs.rs/speedyspec-wp-links-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's link manager as contracts: bookmark reads and bookmark writes the admin routes use.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`links`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/links).

## What it gives you

- `Bookmarks`: `get`, over `get_bookmark()`.
- `BookmarkWrites`: a Repository over `wp_insert_link()`, `wp_update_link()`, `wp_delete_link()` and `wp_set_link_cats()`.
- `Bookmark`: a plain value.
- `BookmarkError`: the failures a link operation cannot hide.
- `keys`: the container keys.

## Install

```sh
cargo add speedyspec-wp-links-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_links_contracts::keys;

assert_eq!(keys::BOOKMARKS, "SpeedySpec\\WpLinks\\Bookmarks");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
