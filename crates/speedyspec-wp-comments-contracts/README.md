# speedyspec-wp-comments-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-comments-contracts.svg)](https://crates.io/crates/speedyspec-wp-comments-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-comments-contracts/badge.svg)](https://docs.rs/speedyspec-wp-comments-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's comments as contracts: comment reads, comment writes and the comment template functions the admin routes use.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`comments`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/comments).

## What it gives you

- `Comments`: `get`, `status`, `counts`, `ids`, `count` and `ids_to_empty`, over `get_comment()`, `wp_count_comments()` and `get_comments()`.
- `CommentWrites`: a Repository over `wp_set_comment_status()`, `wp_trash_comment()`, `wp_delete_comment()`, `wp_update_comment()`, `wp_new_comment()` and the rest of `comment.php`'s writes.
- `CommentTemplates`: `get_comment_author()`, `get_comment_excerpt()`, `get_comment_class()`, `get_comment_link()` and their kin.
- `Comment`, `CommentStatus`, `SetStatus` and `CommentCounts`: plain values.
- `CommentError` and `CommentWriteError`: failures, and the `WP_Error` a write returned.
- `keys`: the container keys.

## Install

```sh
cargo add speedyspec-wp-comments-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_comments_contracts::{CommentStatus, keys};

assert_eq!(keys::COMMENTS, "SpeedySpec\\WpComments\\Comments");
assert_eq!(CommentStatus::Spam.as_str(), "spam");
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
