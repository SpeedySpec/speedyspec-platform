# speedyspec-wp-taxonomy-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-taxonomy-contracts.svg)](https://crates.io/crates/speedyspec-wp-taxonomy-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-taxonomy-contracts/badge.svg)](https://docs.rs/speedyspec-wp-taxonomy-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's taxonomy contracts: the taxonomy registry's state and source, its ports and errors.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`taxonomy`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/taxonomy).

## What it gives you

- `TaxonomyState`: a `WP_Taxonomy` object's 29 public properties, each as PHP holds it, plus the dynamic ones
  `set_props()` assigns, in `get_object_vars()` order (`PROPERTIES`).
- `TaxonomyName` (bytes, with PHP's array-key rule) and `TaxonomyObject`, a registered taxonomy.
- `Taxonomies`, the registry as a read-only source: PHP's `$wp_taxonomies`, which is authoritative during a PHP
  request, or the Rust registry on a native path.
- The ports to code that is not ported yet: `Translator`, `Formatting`, `Notices`, `RequestContext`, `Rewrite`,
  `RestControllers`, `ThemeSupports`, `DefaultTerms` and `Attachments`.
- `TermChoices` and `TermChoice`: a taxonomy's terms as a dropdown, for the settings screens.
- `Terms` and `TermWrites`: term reads and writes (`get_term()`, `wp_insert_term()` and the rest), with their values
  `Term`, `TermLookup`, `TermRefusal`, `TermIds`, `TermDeleted` and `TermWriteError`, for the admin API.
- `TAXONOMIES` and one container key per port.
- `TaxonomyError` for failures, `TermError` for the `WP_Error`s WordPress answers (codes and messages of 7.2-RC2),
  and a `conformance` suite for `Taxonomies`.

## Install

```sh
cargo add speedyspec-wp-taxonomy-contracts
```

## Requirements

Rust 1.99.

## Example

A fresh state holds `WP_Taxonomy`'s declared defaults; a property the class does not declare is kept as a dynamic
one, after the declared ones.

```rust
use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_taxonomy_contracts::{PROPERTIES, TaxonomyState};

let mut state = TaxonomyState::default();
assert_eq!(state.public, PhpValue::Bool(true));
state.set(b"genre_color", PhpValue::Str(b"blue".to_vec()));
assert_eq!(state.properties().len(), PROPERTIES.len() + 1);
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container (`speedyspec-container`). Bind
your own by implementing a port and binding it in its place.

**Ports:** `Attachments`, `DefaultTerms`, `Formatting`, `Notices`, `RequestContext`, `RestControllers`, `Rewrite`,
`Taxonomies`, `TermChoices`, `TermWrites`, `Terms`, `ThemeSupports`, `Translator`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
