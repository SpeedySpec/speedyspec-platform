//! The container keys the journal's ports are bound under, and the journal's limits.

/// The key of the [`JournalStore`](crate::JournalStore) binding.
pub const JOURNAL_STORE: &str = "SpeedySpec\\Admin\\JournalStore";
/// The key of the [`EntryTransaction`](crate::EntryTransaction) binding.
pub const ENTRY_TRANSACTION: &str = "SpeedySpec\\Admin\\EntryTransaction";
/// The key of the [`AdminClock`](crate::AdminClock) binding.
pub const ADMIN_CLOCK: &str = "SpeedySpec\\Admin\\AdminClock";
/// The key of the [`FieldSources`](crate::FieldSources) binding.
pub const FIELD_SOURCES: &str = "SpeedySpec\\Admin\\FieldSources";
/// The key of the [`RouteRunner`](crate::RouteRunner) binding.
pub const ROUTE_RUNNER: &str = "SpeedySpec\\Admin\\RouteRunner";

/// The most entries one journal POST may carry.
pub const MAX_ENTRIES: usize = 50;
/// How long a finished entry is kept, in seconds (30 days).
pub const RETENTION_SECS: i64 = 2_592_000;
/// How old an `Applying` claim must be before another request may take it over, in seconds.
pub const CLAIM_TTL_SECS: i64 = 300;
/// How many rows one purge pass removes.
pub const PURGE_LIMIT: u32 = 500;
