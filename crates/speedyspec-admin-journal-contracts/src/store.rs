//! The journal's persistence ports.

use crate::{EntryId, EntryResult, EntryStatus, JournalEntry, JournalError};

/// An entry as stored: the entry, who sent it, and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredEntry {
    pub entry: JournalEntry,
    /// The WordPress user id the entry belongs to.
    pub user: u64,
    /// The as-of time the entry is replayed at, in milliseconds.
    pub as_of_ms: i64,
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

    /// Records the entry's final `status` and `result`.
    fn record(
        &self,
        id: &EntryId,
        status: EntryStatus,
        result: &EntryResult,
        now_ms: i64,
    ) -> Result<(), JournalError>;

    /// The stored entry with this id.
    fn find(&self, id: &EntryId) -> Result<Option<StoredEntry>, JournalError>;

    /// One page of `user`'s entries in any of `statuses`, with the total count.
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
