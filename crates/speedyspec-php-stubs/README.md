# speedyspec-php-stubs

[![crates.io](https://img.shields.io/crates/v/speedyspec-php-stubs.svg)](https://crates.io/crates/speedyspec-php-stubs)
[![docs.rs](https://docs.rs/speedyspec-php-stubs/badge.svg)](https://docs.rs/speedyspec-php-stubs)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

PHPStorm stubs for SpeedySpec's native PHP APIs: declarations rendered from Rust, checked against the runtime.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** platform. **Seam:** [`php`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/php).

## What it gives you

- `StubFunction` and `StubParam`: a native PHP function's declaration, described in Rust.
- `render`: one stub file (declarations with empty bodies) that IDEs index and PHP never loads.
- `check_or_update`: a test helper that fails when the checked-in stub file is stale, and rewrites it when
  `SPEEDYSPEC_UPDATE_STUBS=1`.
- `missing`: the declared PHP functions an area forgot to describe.

## Install

```sh
cargo add speedyspec-php-stubs
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_php_stubs::{StubFunction, render};

let stub = StubFunction { name: "speedyspec_ping".into(), params: vec![], returns: Some("bool".into()), doc: "Pings.".into() };
assert!(render("Example", &[stub]).contains("function speedyspec_ping(): bool {}"));
```

## Where it fits

Each `-php` area crate lists its PHP surface as `StubFunction`s, keeps a generated `stubs/*.php` beside its code, and
checks in a PHP-backed test that every function it declares has a stub.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
