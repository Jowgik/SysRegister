//! Whether a transaction has read the database's time.

/// The database's time in a transaction: not asked yet, or read once and kept, since it is the same for every read in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clock {
    /// Not asked yet.
    Unread,
    /// Read, in microseconds since 1970-01-01 UTC.
    Read(i64),
}
