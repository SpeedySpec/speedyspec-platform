# speedyspec-wp-rewrite-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-rewrite-contracts.svg)](https://crates.io/crates/speedyspec-wp-rewrite-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-rewrite-contracts/badge.svg)](https://docs.rs/speedyspec-wp-rewrite-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's Rewrite API as contracts: the rewrite state, the ports it reads, and the API other seams call.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`route`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/route).

## What it gives you

- `Rewrite`: the API port other seams call (`using_permalinks`, `url_to_postid`).
- `RewriteStateSource` and `RewriteOptions`: where `WP_Rewrite`'s state and the `rewrite_rules` option live.
- `PageHierarchy`, `PostLookup`, `Permalinks`: what rewriting reads from pages, posts and permalinks.
- `RuleMatcher` and `UrlParsing`: PCRE's `preg_match()` and PHP's `parse_url()`/`parse_str()`, as ports.
- `SiteUrls`, `Multisite`, `WpLoaded`, `PostTypes`, `Taxonomies`, `ViewablePosts`,
  `RandomContentRedirects`, `SiteTranslations`, `PublicQueryVars`: the smaller ports.
- `RewriteState` and its plain values (`PostRef`, `PregMatch`, `UrlParts` and the rest), and `RewriteError`.
- `keys`: the container key of the Rewrite API.

## Install

```sh
cargo add speedyspec-wp-rewrite-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_rewrite_contracts::keys;

assert_eq!(keys::REWRITE, "SpeedySpec\\WpRewrite\\Rewrite");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
