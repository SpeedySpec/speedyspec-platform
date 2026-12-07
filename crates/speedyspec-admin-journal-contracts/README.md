# speedyspec-admin-journal-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-admin-journal-contracts.svg)](https://crates.io/crates/speedyspec-admin-journal-contracts)
[![docs.rs](https://docs.rs/speedyspec-admin-journal-contracts/badge.svg)](https://docs.rs/speedyspec-admin-journal-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

The SpeedySpec admin API's offline journal: the entries a detached admin queues while offline, the per-field diffs a
replay reports, and the ports that store, replay and read current values for them.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`admin`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/admin).

## What it gives you

- `JournalEntry`, `EntryId`, `EntryParams`, `EntryBase` and `ReviewMode`: one queued admin route call, parsed from and
  written to its request JSON (Command).
- `EntryStatus`, `EntryResult`, `FieldDiff` and `LineHunk`: where an entry stands after a replay, and the three-way
  diff of a held or merged one.
- `JournalStore`, `StoredEntry` and `Claim`: where entries are kept (Repository / Data Mapper port).
- `EntryTransaction`: an entry's route run and record commit or roll back together (Unit of Work port).
- `AdminClock` and `FieldSource`: the as-of clock and how a route's current values are read (Strategy).
- `FieldSources`: field sources keyed by route name (Registry).
- `RouteRunner`: replays a registered admin route as the call's user.
- The container keys the ports are bound under, and the journal's limits.
- `parse_rfc3339_ms` and `format_rfc3339_ms`: the journal's time format, with milliseconds.

## Install

```sh
cargo add speedyspec-admin-journal-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_admin_journal_contracts::{EntryStatus, parse_rfc3339_ms};

assert_eq!(
    parse_rfc3339_ms("2026-12-03T10:00:00.123+02:00"),
    Some(1_796_284_800_123)
);
assert!(EntryStatus::parse("needs-review").unwrap().is_held());
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container (`speedyspec-container`). Bind
your own by implementing a port and binding it in their place; a PHP implementation replaces it through the
seam's PHP twin.

**Ports:** `AdminClock`, `EntryTransaction`, `FieldSource`, `FieldSources`, `JournalStore`, `RouteRunner`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
