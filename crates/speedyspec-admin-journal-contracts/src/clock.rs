//! The clock the admin routes read the time from.

/// Strategy: the system clock, or the as-of time of the entry being replayed.
pub trait AdminClock {
    /// The as-of time in milliseconds inside a replay scope, else the system time.
    fn now_ms(&self) -> i64;

    /// [`now_ms`](AdminClock::now_ms) in whole seconds.
    fn now(&self) -> i64 {
        self.now_ms().div_euclid(1000)
    }

    /// The as-of time in milliseconds; `Some` only inside a replay scope.
    fn as_of_ms(&self) -> Option<i64>;
}
