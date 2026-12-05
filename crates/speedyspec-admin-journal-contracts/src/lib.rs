#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The SpeedySpec admin API's offline journal: the entries a detached admin queues while offline, the per-field
//! diffs a replay reports, and the ports that store, replay and read the current values for them.
//!
//! Patterns: Command ([`JournalEntry`] is a serialized admin route call); Repository / Data Mapper port
//! ([`JournalStore`]); Unit of Work port ([`EntryTransaction`]); Strategy ([`AdminClock`], [`FieldSource`]);
//! Registry ([`FieldSources`]); Ports and Adapters (every trait here is a port; implementations live in
//! speedyspec-server).

mod clock;
mod diff;
mod entry;
mod error;
mod fields;
mod keys;
mod runner;
mod store;
mod time;

pub use clock::AdminClock;
pub use diff::{FieldDiff, LineHunk};
pub use entry::{
    EntryBase, EntryId, EntryParams, EntryResult, EntryStatus, JournalEntry, ReviewMode,
};
pub use error::JournalError;
pub use fields::{FieldSource, FieldSources};
pub use keys::{
    ADMIN_CLOCK, CLAIM_TTL_SECS, ENTRY_TRANSACTION, FIELD_SOURCES, JOURNAL_STORE, MAX_ENTRIES,
    PURGE_LIMIT, RETENTION_SECS, ROUTE_RUNNER,
};
pub use runner::RouteRunner;
pub use store::{Claim, EntryTransaction, JournalStore, StoredEntry};
pub use time::{format_rfc3339_ms, parse_rfc3339_ms};
