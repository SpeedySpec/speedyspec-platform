//! The container keys the rewrite implementations bind under. The other ports are wired into the implementation
//! directly, so only the Rewrite API other seams call has a key.

/// [`Rewrite`](crate::Rewrite).
pub const REWRITE: &str = "wp.rewrite.rewrite";
