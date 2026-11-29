# speedyspec-wp-query-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-query-contracts.svg)](https://crates.io/crates/speedyspec-wp-query-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-query-contracts/badge.svg)](https://docs.rs/speedyspec-wp-query-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's query classes contracts: the meta query and date query states, their ports and errors.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`query`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/query).

## What it gives you

- `MetaQueryState` and `ClauseSql`, plus `MetaQueries`: `WP_Meta_Query` as a plain state and the operations over it.
- `DateQueryState`, plus `DateQueries`: `WP_Date_Query` the same way.
- `DateParser` (PHP's `date_create()`), `Escaper` (`esc_html()`) and `Notices` (`_doing_it_wrong()`), the ports the date query leans on.
- `MetaTables` (`_get_meta_table()`), the port the meta query reads its tables through.
- `ObjectStrings` (`(string) $object`, an object's `__toString()`), the port both queries convert an object through
  where WordPress interpolates it or passes it to a `string` parameter.
- SQL text as bytes (`ClauseSql`, `build_time_query()`, the `get_sql()` arguments, clause keys and compares), as
  PHP's strings are: a value that is not UTF-8 reaches the SQL unchanged. Dates, time zones, escaped HTML and
  `_doing_it_wrong()` messages are bytes too.
- `META_QUERIES` and `DATE_QUERIES`, the container keys the implementations bind under.
- `QueryError`, and a `conformance` suite for `MetaQueries` and for `DateQueries`.

## Install

```sh
cargo add speedyspec-wp-query-contracts
```

## Requirements

Rust 1.99.

## Example

A fresh date query state holds the defaults of `WP_Date_Query`'s properties, each as PHP holds it.

```rust
use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_query_contracts::DateQueryState;

let text = |s: &str| PhpValue::Str(s.as_bytes().to_vec());
let state = DateQueryState::default();
assert_eq!(state.relation, text("AND"));
assert_eq!(state.column, text("post_date"));
assert_eq!(state.compare, text("="));
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container (`speedyspec-container`). Bind
your own by implementing a port and binding it in its place.

**Ports:** `DateParser`, `DateQueries`, `Escaper`, `MetaQueries`, `MetaTables`, `Notices`, `ObjectStrings`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
