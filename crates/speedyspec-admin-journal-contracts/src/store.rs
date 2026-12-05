//! The journal's persistence ports.

use crate::{EntryId, EntryResult, EntryStatus, JournalEntry, JournalError};

/// An entry as stored: the entry, who sent it, and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredEntry {
    /// The entry as received.
    pub entry: JournalEntry,
    /// The WordPress user id the entry belongs to.
    pub user: u64,
    /// The as-of time the entry is replayed at, in milliseconds.
    pub as_of_ms: i64,
    /// The row's status: authoritative over `result.status` (a discarded entry keeps its held result).
    pub status: EntryStatus,
    /// The recorded result, once there is one.
    pub result: Option<EntryResult>,
    /// When the server first received the entry, in milliseconds.
    pub received_ms: i64,
    /// When the row last changed, in milliseconds.
    pub updated_ms: i64,
}

/// The outcome of [`JournalStore::claim`].
#[derive(Clone, Debug, PartialEq)]
// The contract's shape is `Existing(StoredEntry)`; a claim is made once per entry, so the size is no cost.
#[allow(clippy::large_enum_variant)]
pub enum Claim {
    /// The caller may apply the entry.
    Claimed,
    /// The id already exists: the stored row.
    Existing(StoredEntry),
}

/// Repository / Data Mapper port: stored journal entries.
pub trait JournalStore {
    /// Inserts `entry` as `Applying` for `user` unless its id exists. A stale `Applying` row (older than
    /// [`CLAIM_TTL_SECS`](crate::CLAIM_TTL_SECS)) of the same user is re-claimed.
    fn claim(
        &self,
        entry: &JournalEntry,
        user: u64,
        as_of_ms: i64,
        now_ms: i64,
    ) -> Result<Claim, JournalError>;

    /// Records the entry's final `status` and `result`. The row must exist (claimed earlier); otherwise
    /// [`JournalError::Store`].
    fn record(
        &self,
        id: &EntryId,
        status: EntryStatus,
        result: &EntryResult,
        now_ms: i64,
    ) -> Result<(), JournalError>;

    /// The stored entry with this id.
    fn find(&self, id: &EntryId) -> Result<Option<StoredEntry>, JournalError>;

    /// Moves the row `id` of `user` from one of `from` to `Applying` (`updated_ms` = `now_ms`), atomically; `true`
    /// when this caller won it, `false` when the row is missing, belongs to another user, or is in another status.
    fn reclaim(
        &self,
        id: &EntryId,
        user: u64,
        from: &[EntryStatus],
        now_ms: i64,
    ) -> Result<bool, JournalError>;

    /// One page of `user`'s entries in any of `statuses`, ordered by `(as_of_ms, id)` ascending, with the total
    /// count. `page` is 1-based and `per_page` at least 1; the total counts every matching row, not just the page;
    /// an empty `statuses` matches nothing.
    fn held(
        &self,
        user: u64,
        statuses: &[EntryStatus],
        page: u32,
        per_page: u32,
    ) -> Result<(Vec<StoredEntry>, u64), JournalError>;

    /// Deletes up to `limit` finished entries (`Applied`, `Merged`, `Failed`, `Discarded`) last updated before
    /// `older_than_ms`; returns how many.
    fn purge(&self, older_than_ms: i64, limit: u32) -> Result<u64, JournalError>;
}

/// Unit of Work port: one entry's route run and its record commit or roll back together.
pub trait EntryTransaction {
    /// Starts the transaction.
    fn begin(&self) -> Result<(), JournalError>;
    /// Commits it.
    fn commit(&self) -> Result<(), JournalError>;
    /// Rolls it back; never fails.
    fn rollback(&self);
}
